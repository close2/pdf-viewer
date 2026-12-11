//! RFC 0017 section 3.8's bands (ADR 4999): a raster of the oracle's past
//! [`xps::Options::band_pixels`] is drawn as horizontal bands within it, and check 3's read-back
//! half holds over the joins between them.
//!
//! Each band is a window of the page's own device grid, placed on the whole pixels where the band
//! above it ends, so the expected value is the module comment of `check`'s: a fallback is the
//! oracle's own pixels, and the read-back is within [`check::LEVEL_BOUND`] of the oracle at every
//! pixel, the rows either side of each join included.
#![expect(
    clippy::expect_used,
    clippy::arithmetic_side_effects,
    reason = "test code: a fixture that does not write must fail loudly, and the arithmetic is on \
              a page of 417 by 209 pixels"
)]

use std::num::NonZeroU64;
use std::sync::Arc;

use pdf_render::paint::{BlendMode, Color, Image, ImageSource, Paint, SampleAlpha};
use pdf_render::{
    Command, DisplayList, FillRule, LineCap, LineJoin, Path, PathCommand, Point, Raster,
    Rasterizer as _, Rect, Size, Stroke, TargetSpec, Transform,
};
use print_job::check;
use print_job::ticket::Ticket;
use print_job::xps::{self, Construct, Limits, PageToWrite, Written};

/// A page of 200 × 100 points at 150 dots per inch: 417 × 209 pixels, each side rounded up so
/// that the raster holds the page (`TargetSpec::for_page`).
fn page() -> DisplayList {
    let mut list = DisplayList::new(Size::new(200.0, 100.0));
    list.set_content_clip(Rect::from_corners(
        Point::new(0.0, 0.0),
        Point::new(200.0, 100.0),
    ));
    list
}

const WIDTH: u32 = 417;
const HEIGHT: u32 = 209;

fn target(list: &DisplayList) -> TargetSpec {
    let target = TargetSpec::for_page(list, 150.0 / 72.0, 1 << 26).expect("a small page");
    assert_eq!((target.width, target.height), (WIDTH, HEIGHT));
    target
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

fn solid(r: f32, g: f32, b: f32) -> Paint {
    Paint::Solid(Color { r, g, b, a: 1.0 })
}

fn fill(path: Path, paint: Paint, blend: BlendMode) -> Command {
    Command::Fill {
        path: Arc::new(path),
        transform: Transform::IDENTITY,
        fill_rule: FillRule::NonZero,
        paint,
        clip: None,
        mask: None,
        blend,
    }
}

/// Marks that cross every join at an angle, antialiased, so that a band placed a row off, or a
/// row drawn twice or not at all, changes pixels on both sides of the join: a slanted stroke, a
/// turned image and a slanted multiplied fill (§11.3.5's `Multiply`, a region of the oracle's).
fn crossing(blend: BlendMode) -> DisplayList {
    let mut list = page();
    list.push(fill(
        rectangle(0.0, 0.0, 200.0, 100.0),
        solid(0.95, 0.9, 0.8),
        BlendMode::Normal,
    ));
    let mut slant = Path::new();
    slant.push(PathCommand::MoveTo(Point::new(10.0, 5.0)));
    slant.push(PathCommand::LineTo(Point::new(190.0, 95.0)));
    list.push(Command::Stroke {
        path: Arc::new(slant),
        transform: Transform::IDENTITY,
        stroke: Stroke {
            width: 3.3,
            adjust: false,
            cap: LineCap::Round,
            join: LineJoin::Miter,
            miter_limit: 10.0,
            dash_array: Vec::new(),
            dash_phase: 0.0,
        },
        paint: solid(0.1, 0.2, 0.7),
        clip: None,
        mask: None,
        blend: BlendMode::Normal,
    });
    let (width, height) = (24_u32, 18_u32);
    let data: Vec<u8> = (0..height)
        .flat_map(|y| {
            (0..width).flat_map(move |x| {
                let r = u8::try_from(x * 10).unwrap_or(255);
                let g = u8::try_from(y * 14).unwrap_or(255);
                [r, g, 90, 255]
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
        transform: Transform::new(60.0, 25.0, -20.0, 70.0, 120.0, 8.0),
        alpha: 1.0,
        clip: None,
        mask: None,
        blend: BlendMode::Normal,
    });
    let mut wedge = Path::new();
    wedge.push(PathCommand::MoveTo(Point::new(20.0, 90.0)));
    wedge.push(PathCommand::LineTo(Point::new(70.0, 10.0)));
    wedge.push(PathCommand::LineTo(Point::new(95.0, 60.0)));
    wedge.push(PathCommand::Close);
    list.push(fill(wedge, solid(0.9, 0.4, 0.2), blend));
    list
}

fn written(list: &DisplayList, raster: bool, band_pixels: Option<NonZeroU64>) -> Written {
    xps::write(
        &[PageToWrite {
            list,
            target: target(list),
            glyphs: &[],
            tiled_fills: &[],
            images: &[],
            colours: &[],
        }],
        &Ticket::default(),
        &xps::Options {
            raster,
            band_pixels,
            ..xps::Options::default()
        },
    )
    .expect("the page writes")
}

fn drawn(list: &DisplayList) -> Raster {
    render_cpu::CpuRasterizer::new()
        .rasterize(list, target(list))
        .expect("the list draws")
}

/// The largest difference in any channel between the oracle's drawing of `list` and the
/// read-back of `written` along device row `row`.
fn row_difference(oracle: &Raster, back: &Raster, row: u32) -> u8 {
    let stride = usize::try_from(WIDTH).expect("small") * 4;
    let start = usize::try_from(row).expect("small") * stride;
    oracle.data[start..start + stride]
        .iter()
        .zip(&back.data[start..start + stride])
        .map(|(a, b)| a.abs_diff(*b))
        .max()
        .unwrap_or(0)
}

/// Check 3's read-back of `written` against `list`, over the whole page and, row by row, over
/// the two rows either side of each of `joins`.
fn read_back_holds_over(list: &DisplayList, written: &Written, joins: &[u32]) {
    let read = xps::read(&written.package, &Limits::default()).expect("the package reads back");
    assert_eq!(read.len(), 1);
    let compared = check::read_back(list, &read[0], target(list)).expect("both draw");
    assert!(compared.within_bound(), "{compared:?}");
    assert!(compared.keeps_every_mark(), "{compared:?}");
    let oracle = drawn(list);
    let back = drawn(&read[0]);
    for &join in joins {
        for row in join.saturating_sub(2)..(join + 2).min(HEIGHT) {
            let difference = row_difference(&oracle, &back, row);
            assert!(
                difference <= check::LEVEL_BOUND,
                "row {row}, at the join above row {join}, is {difference} levels off"
            );
        }
    }
}

/// `--raster` on a page past the band budget: the whole page as the oracle's raster in bands of
/// as many whole rows as the budget holds — 50 rows of 417 pixels, so five bands, the last 9 rows
/// — one fallback stating the five, and the read-back within a level at every join.
#[test]
fn a_whole_page_past_the_budget_is_drawn_in_bands_with_no_seam() {
    let list = crossing(BlendMode::Normal);
    let budget = NonZeroU64::new(u64::from(WIDTH) * 50 + 49);
    let banded = written(&list, true, budget);
    assert_eq!(banded.fallbacks.len(), 1, "{:?}", banded.fallbacks);
    let fallback = &banded.fallbacks[0];
    assert!(fallback.whole_page);
    assert_eq!(fallback.construct, Construct::Asked);
    assert_eq!(fallback.bands, 5, "{fallback:?}");
    assert_eq!(fallback.pixels, u64::from(WIDTH) * u64::from(HEIGHT));
    read_back_holds_over(&list, &banded, &[50, 100, 150, 200]);

    // Within the budget, or with none, the page is one raster, as it always was.
    for budget in [None, NonZeroU64::new(u64::from(WIDTH) * u64::from(HEIGHT))] {
        let whole = written(&list, true, budget);
        assert_eq!(whole.fallbacks[0].bands, 1, "{budget:?}");
        read_back_holds_over(&list, &whole, &[]);
    }
}

/// A region the oracle draws (§11.3.5's `Multiply`) past the budget is banded within its own
/// columns, from its own first row: its width, not the page's, sets the rows a band holds.
#[test]
fn a_region_past_the_budget_is_banded_across_its_own_width() {
    let list = crossing(BlendMode::Multiply);
    let one = written(&list, false, None);
    assert_eq!(one.fallbacks.len(), 1, "{:?}", one.fallbacks);
    let region = &one.fallbacks[0];
    assert_eq!(region.construct, Construct::BlendMode);
    assert!(!region.whole_page);
    assert_eq!(region.bands, 1);
    let quarter = region.pixels.div_ceil(4);

    let banded = written(&list, false, NonZeroU64::new(quarter));
    let fallback = &banded.fallbacks[0];
    assert_eq!(fallback.pixels, region.pixels);
    assert!(fallback.bands >= 4, "{fallback:?}");
    assert!(
        fallback.bands <= 6,
        "a quarter of the region's pixels a band, each band whole rows: {fallback:?}"
    );
    read_back_holds_over(&list, &banded, &[]);
}

/// A budget smaller than one row still draws: a band is at least one row, however wide.
#[test]
fn a_budget_under_one_row_draws_a_row_a_band() {
    let mut list = page();
    list.push(fill(
        rectangle(0.0, 0.0, 200.0, 100.0),
        solid(0.3, 0.6, 0.3),
        BlendMode::Normal,
    ));
    let banded = written(&list, true, NonZeroU64::new(1));
    assert_eq!(banded.fallbacks[0].bands, HEIGHT);
    read_back_holds_over(&list, &banded, &[1, 2, 100, 208]);
}
