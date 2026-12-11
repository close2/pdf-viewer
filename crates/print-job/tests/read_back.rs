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
    let written = xps::write(
        &[PageToWrite {
            list,
            target,
            glyphs: &[],
            tiled_fills: &[],
            images: &[],
            colours: &[],
        }],
        &Ticket::default(),
        &xps::Options::default(),
    )
    .expect("the page writes");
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
            layout: pdf_render::SampleLayout::Rgba,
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
        isolated: true,
        knockout: true,
        alpha_is_shape: false,
        blending: None,
    });
    let (written, compared) = round_trip(&list);
    assert_eq!(written.fallbacks.len(), 1);
    assert!(written.fallbacks[0].whole_page);
    assert_eq!(written.fallbacks[0].construct, Construct::Knockout);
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
            glyphs: &[],
            tiled_fills: &[],
            images: &[],
            colours: &[],
        }],
        &Ticket::default(),
        &xps::Options::default(),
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
            glyphs: &[],
            tiled_fills: &[],
            images: &[],
            colours: &[],
        }],
        &Ticket::default(),
        &xps::Options::default(),
    )
    .expect("the page writes");
    let mut damaged = written.package.clone();
    let middle = damaged.len() / 2;
    damaged[middle] ^= 0xFF;
    assert!(xps::read(&damaged, &Limits::default()).is_err());
    assert!(xps::read(&written.package[..middle], &Limits::default()).is_err());
}

/// An isolated group whose alpha is shape (§11.6.4.3), clipped, under an alpha soft mask over the
/// whole page, its first element's outline the clip's own on three sides; `apart` keeps its second
/// element clear of the first, and otherwise lays it across the clip's right edge over the first.
fn shape_group(apart: bool) -> DisplayList {
    let mut list = page();
    list.push(fill(
        rectangle(0.0, 0.0, 200.0, 100.0),
        FillRule::NonZero,
        solid(1.0, 1.0, 0.0, 1.0),
    ));
    let clip = list
        .add_clip(Clip {
            path: rectangle(20.3, 10.3, 150.7, 90.7),
            transform: Transform::IDENTITY,
            fill_rule: FillRule::NonZero,
            parent: None,
        })
        .expect("room for a clip");
    let mask = list
        .add_soft_mask(SoftMask {
            // Over the whole page, so that the group's edges are not masked away.
            commands: vec![
                fill(
                    rectangle(0.0, 0.0, 200.0, 100.0),
                    FillRule::NonZero,
                    solid(0.0, 0.0, 0.0, 0.6),
                ),
                fill(
                    ring(100.0, 50.0),
                    FillRule::NonZero,
                    solid(0.0, 0.0, 0.0, 0.9),
                ),
            ],
            kind: SoftMaskKind::Alpha,
            transfer: None,
            luminance: None,
            black: None,
        })
        .expect("room for a mask");
    let (right, ring_at) = if apart { (80.0, 125.0) } else { (150.7, 140.0) };
    let mut coincident = fill(
        rectangle(20.3, 10.3, right, 90.7),
        FillRule::NonZero,
        solid(0.0, 0.3, 1.0, 1.0),
    );
    coincident.set_clip(Some(clip));
    let mut second = fill(
        ring(ring_at, 50.0),
        FillRule::NonZero,
        solid(1.0, 0.0, 0.3, 1.0),
    );
    second.set_clip(Some(clip));
    list.push(Command::Group {
        commands: vec![coincident, second],
        alpha: 0.8,
        clip: Some(clip),
        mask: Some(mask),
        blend: BlendMode::Normal,
        isolated: true,
        knockout: false,
        alpha_is_shape: true,
        blending: None,
    });
    list
}

/// Where every element is painted inside the group's clip and no two reach one pixel, the group's
/// own clip is not written (ADR 4469), and the page reads back within a level — the edges where
/// the clip and a mark coincide included, which §8.5.4 makes one set and the oracle composes as
/// one (ADR 0492).
#[test]
fn a_clipped_group_whose_alpha_is_shape_is_vectors_where_its_elements_are_clipped() {
    exact(&shape_group(true));
}

/// Two elements covering one edge pixel accumulate past the clip's coverage there, which the
/// oracle's intersection takes back and an unclipped group would not: the group stays a region.
#[test]
fn a_clipped_group_whose_alpha_is_shape_with_elements_meeting_is_a_region() {
    let (written, compared) = round_trip(&shape_group(false));
    assert_eq!(
        written
            .fallbacks
            .iter()
            .map(|fallback| fallback.construct)
            .collect::<Vec<_>>(),
        [Construct::AlphaIsShapeClipped]
    );
    assert!(compared.within_bound(), "{compared:?}");
}

/// The same group with an element painted outside its clip: the group's clip is then all that
/// bounds that element, and it stays the oracle's region (ADR 4450).
#[test]
fn a_clipped_group_whose_alpha_is_shape_with_an_unclipped_element_is_a_region() {
    let mut list = page();
    let clip = list
        .add_clip(Clip {
            path: rectangle(20.3, 10.3, 150.7, 90.7),
            transform: Transform::IDENTITY,
            fill_rule: FillRule::NonZero,
            parent: None,
        })
        .expect("room for a clip");
    let mut clipped = fill(
        ring(60.0, 50.0),
        FillRule::NonZero,
        solid(0.0, 0.3, 1.0, 1.0),
    );
    clipped.set_clip(Some(clip));
    let unclipped = fill(
        ring(140.0, 50.0),
        FillRule::NonZero,
        solid(1.0, 0.0, 0.3, 1.0),
    );
    list.push(Command::Group {
        commands: vec![clipped, unclipped],
        alpha: 1.0,
        clip: Some(clip),
        mask: None,
        blend: BlendMode::Normal,
        isolated: true,
        knockout: false,
        alpha_is_shape: true,
        blending: None,
    });
    let (written, compared) = round_trip(&list);
    assert_eq!(written.fallbacks.len(), 1, "{:?}", written.fallbacks);
    assert_eq!(
        written.fallbacks[0].construct,
        Construct::AlphaIsShapeClipped
    );
    assert!(compared.within_bound(), "{compared:?}");
}

/// A gradient of samples, `width × height`, opaque.
fn samples(width: u32, height: u32) -> Vec<u8> {
    (0..height)
        .flat_map(|y| {
            (0..width).flat_map(move |x| {
                let r = u8::try_from(x.saturating_mul(255).checked_div(width).unwrap_or(0))
                    .unwrap_or(255);
                let g = u8::try_from(y.saturating_mul(255).checked_div(height).unwrap_or(0))
                    .unwrap_or(255);
                [
                    r,
                    g,
                    u8::try_from(x.wrapping_mul(7).wrapping_add(y.wrapping_mul(13)) & 0xFF)
                        .unwrap_or(0),
                    255,
                ]
            })
        })
        .collect()
}

fn image(width: u32, height: u32, interpolate: bool, transform: Transform) -> Command {
    Command::Image {
        image: ImageSource::Decoded(Image {
            width,
            height,
            data: samples(width, height).into(),
            interpolate,
            sample_alpha: SampleAlpha::Opacity,
            layout: pdf_render::SampleLayout::Rgba,
        }),
        transform,
        alpha: 1.0,
        clip: None,
        mask: None,
        blend: BlendMode::Normal,
    }
}

/// §8.9.5.3's `/Interpolate false` on an image drawn larger than its samples, upright and turned:
/// the oracle colours each pixel by the sample its centre maps back to (§10.7.4), and those pixels
/// are what is written, under the image's square as a clip (ADR 4470), so the page reads back
/// within a level with no region.
#[test]
fn an_unsmoothed_magnified_image_is_its_pixels_under_its_square() {
    for transform in [
        Transform::new(120.3, 0.0, 0.0, 70.6, 40.2, 15.1),
        Transform::new(110.0, 30.0, -25.0, 60.0, 60.0, 10.0),
    ] {
        let mut list = page();
        list.push(fill(
            rectangle(0.0, 0.0, 200.0, 100.0),
            FillRule::NonZero,
            solid(0.2, 0.6, 0.2, 1.0),
        ));
        list.push(image(7, 5, false, transform));
        exact(&list);
    }
}

/// An image with more samples than the job has pixels for is the oracle's own reduction of them
/// (ADR 4471): the package carries fewer samples, and reads back within a level.
#[test]
fn an_image_finer_than_the_job_is_reduced_to_it() {
    let mut list = page();
    // 600 × 450 samples over 60 × 45 points, at 150 dots per inch about 125 × 94 pixels.
    list.push(image(
        600,
        450,
        true,
        Transform::new(60.0, 0.0, 0.0, 45.0, 30.0, 20.0),
    ));
    exact(&list);
    let target = target(&list);
    let written = xps::write(
        &[PageToWrite {
            list: &list,
            target,
            glyphs: &[],
            tiled_fills: &[],
            images: &[],
            colours: &[],
        }],
        &Ticket::default(),
        &xps::Options::default(),
    )
    .expect("writes");
    let read = xps::read(&written.package, &Limits::default()).expect("reads back");
    let Some(Command::Image {
        image: ImageSource::Decoded(placed),
        ..
    }) = read[0].commands().first()
    else {
        panic!("the image reads back as an image");
    };
    assert!(
        placed.width < 300 && placed.height < 225,
        "{} × {}",
        placed.width,
        placed.height
    );
}

/// A chain of clips each one rectangle, deeper than ECMA-388 section 18.2's sixteen canvases:
/// nested ones are their innermost rectangle (§8.5.4's intersection, ADR 4472) and fit, crossing
/// ones are not merged and the chain stays a region.
#[test]
fn nested_rectangle_clips_are_their_innermost_and_crossing_ones_stay_a_region() {
    let mut nested = page();
    let mut crossing = page();
    let (mut inner, mut across) = (None, None);
    for step in 0..24_u8 {
        let inset = f32::from(step);
        inner = Some(
            nested
                .add_clip(Clip {
                    path: rectangle(inset, inset * 0.5, 200.0 - inset * 1.5, 100.0 - inset),
                    transform: Transform::IDENTITY,
                    fill_rule: FillRule::NonZero,
                    parent: inner,
                })
                .expect("room for a clip"),
        );
        let path = if step % 2 == 0 {
            rectangle(10.0, 0.0, 190.0, 100.0)
        } else {
            rectangle(0.0, 10.0, 200.0, 90.0)
        };
        across = Some(
            crossing
                .add_clip(Clip {
                    path,
                    transform: Transform::IDENTITY,
                    fill_rule: FillRule::NonZero,
                    parent: across,
                })
                .expect("room for a clip"),
        );
    }
    for (list, clip) in [(&mut nested, inner), (&mut crossing, across)] {
        let mut command = fill(
            ring(100.0, 50.0),
            FillRule::NonZero,
            solid(0.1, 0.2, 0.7, 1.0),
        );
        command.set_clip(clip);
        list.push(command);
    }
    exact(&nested);
    let (written, compared) = round_trip(&crossing);
    assert_eq!(
        written
            .fallbacks
            .iter()
            .map(|fallback| fallback.construct)
            .collect::<Vec<_>>(),
        [Construct::NestedTooDeep]
    );
    assert!(compared.within_bound(), "{compared:?}");
}

/// A grey image is written as a grey PNG and a stencil's coverage as the four bytes it stands for,
/// and each reads back as its four-byte twin does, within a level of the oracle; one coverage plane
/// under two paints is two images, so two parts rather than the first served twice (ADR 6453).
#[test]
fn one_byte_images_read_back_as_their_four_byte_twins() {
    use pdf_render::SampleLayout;

    let (width, height) = (24_u32, 18_u32);
    let levels: Arc<Vec<u8>> = Arc::new(
        (0..width.saturating_mul(height))
            .map(|i| u8::try_from(i.wrapping_mul(7) & 0xFF).unwrap_or(0))
            .collect(),
    );
    let coverage: Arc<Vec<u8>> = Arc::new(
        (0..width.saturating_mul(height))
            .map(|i| if i.is_multiple_of(3) { 0 } else { 255 })
            .collect(),
    );
    let image = |data: &Arc<Vec<u8>>, layout| Image {
        width,
        height,
        data: Arc::clone(data),
        layout,
        interpolate: true,
        sample_alpha: SampleAlpha::Shape,
    };
    let one_byte = [
        image(&levels, SampleLayout::Grey),
        image(
            &coverage,
            SampleLayout::Coverage {
                paint: [200, 30, 90, 255],
            },
        ),
        image(
            &coverage,
            SampleLayout::Coverage {
                paint: [10, 140, 250, 255],
            },
        ),
    ];
    let twins = one_byte.clone().map(|image| Image {
        data: image.rgba_samples().into_owned().into(),
        layout: SampleLayout::Rgba,
        ..image
    });
    let placed = [
        Transform::new(48.0, 0.0, 0.0, 36.0, 10.0, 20.0),
        Transform::new(48.0, 0.0, 0.0, 36.0, 75.0, 20.0),
        Transform::new(48.0, 0.0, 0.0, 36.0, 140.0, 20.0),
    ];
    let page_of = |images: &[Image; 3]| {
        let mut list = page();
        for (image, transform) in images.iter().zip(placed) {
            list.push(Command::Image {
                image: ImageSource::Decoded(image.clone()),
                transform,
                alpha: 1.0,
                clip: None,
                mask: None,
                blend: BlendMode::Normal,
            });
        }
        list
    };
    let (written, compared) = round_trip(&page_of(&one_byte));
    assert!(compared.within_bound(), "{compared:?}");
    assert_eq!(
        written.samples_encoded, 3,
        "a coverage under two paints is two parts"
    );
    let (twins_written, _) = round_trip(&page_of(&twins));
    let read = xps::read(&written.package, &Limits::default()).expect("the package reads back");
    let twins_read =
        xps::read(&twins_written.package, &Limits::default()).expect("the package reads back");
    assert_eq!(read[0].commands(), twins_read[0].commands());
}
