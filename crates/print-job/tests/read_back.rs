//! Check 3's read-back half (ADR 4428 point 1) over hand-built print display lists, one exact row
//! of RFC 0017 §3.5 each, and the fallback rows named.
//!
//! Each expected value follows from the clauses the row cites and from `check`'s derived bound —
//! every exact row draws within one level of the oracle, a fallback is the oracle's own pixels —
//! and nothing else is compared.
#![expect(
    clippy::expect_used,
    reason = "test code: a fixture that does not write must fail loudly"
)]

use std::sync::Arc;

use pdf_render::paint::{BlendMode, Color, Image, ImageSource, Paint, SampleAlpha};
use pdf_render::{
    Clip, Command, DisplayList, FillRule, LineCap, LineJoin, Path, PathCommand, Point, Rect, Size,
    SoftMask, SoftMaskKind, Stroke, TargetSpec, Transform,
};
use print_job::check::{self, ReadBack};
use print_job::ticket::Ticket;
use print_job::xps::{self, Construct, Limits, PageToWrite, Written};

/// A page of 200 × 100 points, drawn at 150 dots per inch.
fn page() -> DisplayList {
    let mut list = DisplayList::new(Size::new(200.0, 100.0));
    list.set_content_clip(Rect::from_corners(
        Point::new(0.0, 0.0),
        Point::new(200.0, 100.0),
    ));
    list
}

fn target(list: &DisplayList) -> TargetSpec {
    TargetSpec::for_page(list, 150.0 / 72.0, 1 << 26).expect("a small page has a target")
}

fn rectangle(x0: f32, y0: f32, x1: f32, y1: f32) -> Path {
    let mut path = Path::new();
    path.push(PathCommand::MoveTo(Point::new(x0, y0)));
    path.push(PathCommand::LineTo(Point::new(x1, y0)));
    path.push(PathCommand::LineTo(Point::new(x1, y1)));
    path.push(PathCommand::LineTo(Point::new(x0, y1)));
    path.push(PathCommand::Close);
    path
}

/// A glyph-like outline: a ring of two cubic contours, so that the two fill rules differ
/// (§8.5.3.3.2 and §8.5.3.3.3: the inner contour turns the same way, so nonzero fills the hole and
/// even-odd leaves it).
fn ring(cx: f32, cy: f32) -> Path {
    let mut path = Path::new();
    for radius in [20.0_f32, 10.0] {
        let k = radius * 0.552_284_8;
        path.push(PathCommand::MoveTo(Point::new(cx + radius, cy)));
        path.push(PathCommand::CurveTo(
            Point::new(cx + radius, cy + k),
            Point::new(cx + k, cy + radius),
            Point::new(cx, cy + radius),
        ));
        path.push(PathCommand::CurveTo(
            Point::new(cx - k, cy + radius),
            Point::new(cx - radius, cy + k),
            Point::new(cx - radius, cy),
        ));
        path.push(PathCommand::CurveTo(
            Point::new(cx - radius, cy - k),
            Point::new(cx - k, cy - radius),
            Point::new(cx, cy - radius),
        ));
        path.push(PathCommand::CurveTo(
            Point::new(cx + k, cy - radius),
            Point::new(cx + radius, cy - k),
            Point::new(cx + radius, cy),
        ));
        path.push(PathCommand::Close);
    }
    path
}

fn solid(r: f32, g: f32, b: f32, a: f32) -> Paint {
    Paint::Solid(Color { r, g, b, a })
}

fn fill(path: Path, rule: FillRule, paint: Paint) -> Command {
    Command::Fill {
        path: Arc::new(path),
        transform: Transform::IDENTITY,
        fill_rule: rule,
        paint,
        clip: None,
        mask: None,
        blend: BlendMode::Normal,
    }
}

/// Writes the page, reads it back, and compares; returns what was written and the comparison.
fn round_trip(list: &DisplayList) -> (Written, ReadBack) {
    let target = target(list);
    let written =
        xps::write(&[PageToWrite { list, target }], &Ticket::default()).expect("the page writes");
    let read = xps::read(&written.package, &Limits::default()).expect("the package reads back");
    assert_eq!(read.len(), 1);
    assert_eq!(read[0].page_size, list.page_size);
    let compared = check::read_back(list, &read[0], target).expect("both draw");
    (written, compared)
}

fn exact(list: &DisplayList) -> ReadBack {
    let (written, compared) = round_trip(list);
    assert!(
        written.fallbacks.is_empty(),
        "an exact row needs no fallback: {:?}",
        written.fallbacks
    );
    assert!(compared.within_bound(), "{compared:?}");
    assert!(compared.keeps_every_mark(), "{compared:?}");
    assert!(compared.inked > 0, "the fixture drew something");
    compared
}

/// §8.5.3.3: both fill rules, and cubic segments (ECMA-388 section 11.2, `F0`/`F1` and `C`).
#[test]
fn fills_under_both_rules_with_cubics_read_back_within_a_level() {
    let mut list = page();
    list.push(fill(
        ring(50.0, 50.0),
        FillRule::NonZero,
        solid(0.2, 0.4, 0.6, 1.0),
    ));
    list.push(fill(
        ring(150.0, 50.0),
        FillRule::EvenOdd,
        solid(0.9, 0.1, 0.1, 1.0),
    ));
    exact(&list);
}

/// §11.6.4.4's constant alpha as ECMA-388 section 14.1's `Opacity`, written as a number: no
/// rounding to 256 levels, so a translucent fill over another reads back within the colour bound.
#[test]
fn constant_alpha_is_an_opacity_and_reads_back_within_a_level() {
    let mut list = page();
    list.push(fill(
        rectangle(10.0, 10.0, 120.0, 90.0),
        FillRule::NonZero,
        solid(0.0, 0.0, 1.0, 1.0),
    ));
    list.push(fill(
        rectangle(60.0, 20.0, 190.0, 80.0),
        FillRule::NonZero,
        solid(1.0, 0.5, 0.0, 0.37),
    ));
    exact(&list);
}

/// §8.5.4's clipping, nested: each link of the chain a canvas with its own transform and rule.
#[test]
fn a_nested_clip_chain_reads_back_within_a_level() {
    let mut list = page();
    let outer = list
        .add_clip(Clip {
            path: ring(100.0, 50.0),
            transform: Transform::IDENTITY,
            fill_rule: FillRule::EvenOdd,
            parent: None,
        })
        .expect("room for a clip");
    let inner = list
        .add_clip(Clip {
            path: rectangle(0.0, 0.0, 40.0, 40.0),
            transform: Transform::new(1.0, 0.2, -0.2, 1.0, 90.0, 30.0),
            fill_rule: FillRule::NonZero,
            parent: Some(outer),
        })
        .expect("room for a clip");
    for (clip, colour) in [(Some(outer), 0.3), (Some(inner), 0.8), (Some(outer), 0.5)] {
        let mut command = fill(
            rectangle(0.0, 0.0, 200.0, 100.0),
            FillRule::NonZero,
            solid(colour, 0.2, 0.2, 1.0),
        );
        command.set_clip(clip);
        list.push(command);
    }
    exact(&list);
}

/// §8.4.3's line width, caps, joins and dashes as ECMA-388 section 18.6's pen, the dashes divided
/// by the width (ADR 4423 point 1), under a transform the pen follows (section 19.39).
#[test]
fn strokes_with_caps_joins_and_dashes_read_back_within_a_level() {
    let mut list = page();
    let mut zigzag = Path::new();
    zigzag.push(PathCommand::MoveTo(Point::new(10.0, 10.0)));
    zigzag.push(PathCommand::LineTo(Point::new(40.0, 80.0)));
    zigzag.push(PathCommand::LineTo(Point::new(70.0, 15.0)));
    zigzag.push(PathCommand::CurveTo(
        Point::new(90.0, 90.0),
        Point::new(120.0, 90.0),
        Point::new(140.0, 20.0),
    ));
    for (cap, join, dashes, shift) in [
        (LineCap::Butt, LineJoin::Miter, vec![], 0.0),
        (
            LineCap::Round,
            LineJoin::Round,
            vec![6.0, 3.0, 1.0, 2.0],
            20.0,
        ),
        (LineCap::Square, LineJoin::Bevel, vec![4.0, 4.0], 40.0),
    ] {
        list.push(Command::Stroke {
            path: Arc::new(zigzag.clone()),
            transform: Transform::new(0.9, 0.0, 0.1, 0.8, shift, 5.0),
            stroke: Stroke {
                width: 3.5,
                adjust: false,
                cap,
                join,
                miter_limit: 10.0,
                dash_array: dashes,
                dash_phase: 1.5,
            },
            paint: solid(0.1, 0.5, 0.2, 1.0),
            clip: None,
            mask: None,
            blend: BlendMode::Normal,
        });
    }
    exact(&list);
}

/// §8.9's image as a PNG of its decoded samples, alpha included (ADR 4426 point 2), placed by its
/// unit square with its first row at the top (§8.9.4), under a constant alpha.
#[test]
fn an_image_reads_back_within_a_level() {
    let mut list = page();
    let (width, height) = (40_u32, 30_u32);
    let data: Vec<u8> = (0..height)
        .flat_map(|y| {
            (0..width).flat_map(move |x| {
                let r = u8::try_from(x * 6).unwrap_or(255);
                let g = u8::try_from(y * 8).unwrap_or(255);
                [r, g, 128, if x < 5 { 100 } else { 255 }]
            })
        })
        .collect();
    list.push(Command::Image {
        image: ImageSource::Decoded(Image {
            width,
            height,
            data: data.into(),
            interpolate: true,
            sample_alpha: SampleAlpha::Opacity,
        }),
        transform: Transform::new(120.0, 10.0, -5.0, 70.0, 40.0, 15.0),
        alpha: 0.8,
        clip: None,
        mask: None,
        blend: BlendMode::Normal,
    });
    exact(&list);
}

/// §11.4.5's isolated group under `Normal` as a canvas with an opacity (ECMA-388 section 18.5 rule
/// 6), and §11.6.5.1's alpha soft mask as its `OpacityMask` (section 13.8).
#[test]
fn an_isolated_group_under_an_alpha_mask_reads_back_within_a_level() {
    let mut list = page();
    list.push(fill(
        rectangle(0.0, 0.0, 200.0, 100.0),
        FillRule::NonZero,
        solid(1.0, 1.0, 0.0, 1.0),
    ));
    let mask = list
        .add_soft_mask(SoftMask {
            commands: vec![fill(
                ring(100.0, 50.0),
                FillRule::NonZero,
                solid(0.0, 0.0, 0.0, 0.6),
            )],
            kind: SoftMaskKind::Alpha,
            transfer: None,
            luminance: None,
            black: None,
        })
        .expect("room for a mask");
    list.push(Command::Group {
        commands: vec![
            fill(
                rectangle(20.0, 10.0, 150.0, 90.0),
                FillRule::NonZero,
                solid(0.0, 0.3, 1.0, 1.0),
            ),
            fill(
                rectangle(60.0, 30.0, 190.0, 70.0),
                FillRule::NonZero,
                solid(1.0, 0.0, 0.3, 0.5),
            ),
        ],
        alpha: 0.7,
        clip: None,
        mask: Some(mask),
        blend: BlendMode::Normal,
        isolated: true,
        knockout: false,
        alpha_is_shape: false,
        blending: None,
    });
    exact(&list);
}

/// ADR 4422 point 4: a path drawn more than once — a page's repeated glyph — is one shared
/// geometry in the page's resources, and every use of it reads back.
#[test]
fn a_repeated_outline_is_one_shared_geometry() {
    let mut list = page();
    let glyph = Arc::new(ring(0.0, 0.0));
    for step in 0..6_u8 {
        list.push(Command::Fill {
            path: Arc::clone(&glyph),
            transform: Transform::new(0.5, 0.0, 0.0, 0.5, 15.0 + 30.0 * f32::from(step), 50.0),
            fill_rule: FillRule::NonZero,
            paint: solid(0.0, 0.0, 0.0, 1.0),
            clip: None,
            mask: None,
            blend: BlendMode::Normal,
        });
    }
    let (written, compared) = round_trip(&list);
    assert_eq!(written.fallbacks, []);
    assert!(
        compared.within_bound() && compared.keeps_every_mark(),
        "{compared:?}"
    );
    // The six uses share one resource exactly when the reader hands back one outline for all six.
    let read = xps::read(&written.package, &Limits::default()).expect("reads");
    let paths: Vec<_> = read[0]
        .commands()
        .iter()
        .filter_map(|command| command.path().map(Arc::as_ptr))
        .collect();
    assert_eq!(paths.len(), 6);
    assert!(
        paths.windows(2).all(|pair| pair[0] == pair[1]),
        "one shared geometry"
    );
}

/// ADR 4427: a blend mode XPS has no composition for (§11.3.5; ECMA-388 section 18.5 has the
/// painter's model alone) is the oracle's region, named by its row, and the page still reads back
/// within the bound — the region is the oracle's own pixels.
#[test]
fn a_blend_mode_is_a_named_region_of_the_oracles_pixels() {
    let mut list = page();
    list.push(fill(
        rectangle(0.0, 0.0, 200.0, 100.0),
        FillRule::NonZero,
        solid(0.2, 0.7, 0.9, 1.0),
    ));
    list.push(Command::Fill {
        path: Arc::new(rectangle(30.0, 20.0, 80.0, 60.0)),
        transform: Transform::IDENTITY,
        fill_rule: FillRule::NonZero,
        paint: solid(0.9, 0.3, 0.1, 1.0),
        clip: None,
        mask: None,
        blend: BlendMode::Multiply,
    });
    list.push(fill(
        ring(150.0, 50.0),
        FillRule::EvenOdd,
        solid(0.0, 0.0, 0.0, 1.0),
    ));
    let (written, compared) = round_trip(&list);
    assert_eq!(written.fallbacks.len(), 1, "{:?}", written.fallbacks);
    let region = &written.fallbacks[0];
    assert_eq!(region.construct, Construct::BlendMode);
    assert!(!region.whole_page);
    assert!(
        region.rect.min.x <= 30.0 && region.rect.max.x >= 80.0,
        "{region:?}"
    );
    assert!(
        compared.within_bound() && compared.keeps_every_mark(),
        "{compared:?}"
    );
}

/// ADR 4427 point 1: regions covering more than half the page make it one raster of the page.
#[test]
fn regions_past_half_the_page_make_it_one_raster() {
    let mut list = page();
    list.push(Command::Group {
        commands: vec![fill(
            rectangle(0.0, 0.0, 200.0, 100.0),
            FillRule::NonZero,
            solid(0.5, 0.5, 0.5, 1.0),
        )],
        alpha: 0.5,
        clip: None,
        mask: None,
        blend: BlendMode::Normal,
        isolated: false,
        knockout: false,
        alpha_is_shape: false,
        blending: None,
    });
    let (written, compared) = round_trip(&list);
    assert_eq!(written.fallbacks.len(), 1);
    assert!(written.fallbacks[0].whole_page);
    assert_eq!(written.fallbacks[0].construct, Construct::NonIsolatedGroup);
    assert!(compared.within_bound(), "{compared:?}");
}

/// The check catches what it exists for: a package missing a mark the oracle drew fails
/// `keeps_every_mark`, as a field value lost by the writer would.
#[test]
fn a_mark_missing_from_the_package_fails_the_check() {
    let mut list = page();
    list.push(fill(
        ring(100.0, 50.0),
        FillRule::NonZero,
        solid(0.0, 0.0, 0.0, 1.0),
    ));
    let target = target(&list);
    let empty = page();
    let written = xps::write(
        &[PageToWrite {
            list: &empty,
            target,
        }],
        &Ticket::default(),
    )
    .expect("the page writes");
    let read = xps::read(&written.package, &Limits::default()).expect("reads");
    let compared = check::read_back(&list, &read[0], target).expect("both draw");
    assert!(!compared.keeps_every_mark(), "{compared:?}");
    assert!(!compared.within_bound());
}

/// Bytes that are not a package this writer made are refused, never half-read.
#[test]
fn a_damaged_package_is_refused() {
    let list = page();
    let written = xps::write(
        &[PageToWrite {
            list: &list,
            target: target(&list),
        }],
        &Ticket::default(),
    )
    .expect("the page writes");
    let mut damaged = written.package.clone();
    let middle = damaged.len() / 2;
    damaged[middle] ^= 0xFF;
    assert!(xps::read(&damaged, &Limits::default()).is_err());
    assert!(xps::read(&written.package[..middle], &Limits::default()).is_err());
}
