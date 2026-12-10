//! A hairline at a surface's first row or first column is the page's there — ISO 32000-2 §10.7.4,
//! ADR 5565.
//!
//! # What the expected values come from
//!
//! §10.7.4 identifies a pixel by its device coordinates alone:
//!
//! > Pixel boundaries always fall on integer coordinates in device space.
//!
//! A strip and a window are rectangles of the page's own device grid whose corners are whole
//! pixels, so every pixel of one is a pixel of the page and owes what the page drawn whole has
//! there. No renderer enters the expected value: each test draws the page whole and compares every
//! division of it with the same pixels of it, byte for byte.
//!
//! # What the marks are
//!
//! Strokes §8.4.3.2's thinnest line draws under a matrix that stretches the two axes unlike, which
//! the backend hands to `tiny-skia`'s hairline (ADR 3333): a round dot of no length, as
//! `poppler-57-0.pdf`'s stroke under `/SA` is, a short diagonal, a long shallow line and a long
//! steep one, each in all three caps, set at fractions of a pixel off the rows and columns the
//! divisions below cut at. The library's blitters clamped a hairline's pixel pair into the surface
//! at its first row and first column, so before ADR 5565 a window or a strip drew these a row or a
//! column off, or not at all.
//!
//! The same marks are drawn again under a dash pattern: the library cuts a dashed path into its
//! dashes in the path's own space and draws each as a hairline, so each dash owes the page what an
//! undashed hairline does (ADR 5701).

#![expect(
    clippy::expect_used,
    clippy::arithmetic_side_effects,
    clippy::cast_precision_loss,
    reason = "test code: a panic with a message is the intended failure mode, and the arithmetic \
              is over rasters this file sized itself"
)]

use std::sync::Arc;

use pdf_render::{
    BlendMode, Color, Command, DisplayList, LineCap, LineJoin, Paint, Path, PathCommand, Point,
    Raster, Rasterizer as _, Size, Stroke, TargetSpec, Transform,
};
use render_cpu::{CpuRasterizer, Shown};

/// The page's width in pixels.
const WIDE: u32 = 160;

/// The page's height in pixels.
const TALL: u32 = 120;

/// A dash pattern in the path's own units, short enough that every long mark is cut many times and
/// the short ones once or not at all.
const DASH: [f32; 2] = [1.3, 0.9];

/// The rows and columns every division below cuts at, and about which the marks are set.
const CUTS: [u32; 3] = [31, 60, 97];

/// One pixel a unit, flipped as `TargetSpec::for_page` flips a page.
fn target() -> TargetSpec {
    TargetSpec {
        width: WIDE,
        height: TALL,
        transform: Transform::new(1.0, 0.0, 0.0, -1.0, 0.0, TALL as f32),
    }
}

/// A stroke from `(0, 0)` to `to` under `cap`, set at the device point `at`, under a matrix whose
/// axes stretch unlike so that the thinnest line is the library's hairline.
fn hairline(at: (f32, f32), to: (f32, f32), cap: LineCap, dash: &[f32]) -> Command {
    let mut path = Path::new();
    path.push(PathCommand::MoveTo(Point::new(0.0, 0.0)));
    path.push(PathCommand::LineTo(Point::new(to.0, to.1)));
    Command::Stroke {
        path: Arc::new(path),
        transform: Transform::new(0.8, 0.0, 0.0, 1.3, at.0, TALL as f32 - at.1),
        stroke: Stroke {
            width: 0.0,
            adjust: false,
            cap,
            join: LineJoin::Miter,
            miter_limit: 10.0,
            dash_array: dash.to_vec(),
            dash_phase: if dash.is_empty() { 0.0 } else { 0.37 },
        },
        paint: Paint::Solid(Color::BLACK),
        clip: None,
        mask: None,
        blend: BlendMode::Normal,
    }
}

/// The marks, each kind set at a fraction above, on and below every row and column of [`CUTS`],
/// under the dash pattern `dash` (none where it is empty).
fn page(dash: &[f32]) -> DisplayList {
    let mut list = DisplayList::new(Size::new(WIDE as f32, TALL as f32));
    let kinds: [(f32, f32); 4] = [(0.012, -0.008), (2.3, 1.7), (40.0, -2.9), (1.9, -37.0)];
    let fractions = [-1.47, -0.97, -0.51, 0.03, 0.49, 1.21];
    let caps = [LineCap::Round, LineCap::Butt, LineCap::Square];
    for (index, &cut) in CUTS.iter().enumerate() {
        for (slot, &fraction) in fractions.iter().enumerate() {
            let near = cut as f32 + fraction;
            let along = 7.3 + 9.7 * slot as f32 + 3.1 * index as f32;
            for (kind, &to) in kinds.iter().enumerate() {
                let cap = caps[(slot + kind) % caps.len()];
                // Once beside a row, and once beside a column.
                list.push(hairline((along + 2.9 * kind as f32, near), to, cap, dash));
                list.push(hairline((near, along + 2.9 * kind as f32), to, cap, dash));
            }
        }
    }
    list
}

/// The pixel at `(x, y)` of `raster`.
fn pixel(raster: &Raster, x: u32, y: u32) -> [u8; 4] {
    let at = ((y * raster.width + x) * 4) as usize;
    raster.data[at..at + 4].try_into().expect("four bytes")
}

/// The pixels of `window` that are not the page's at `shown`, with the first of them.
fn differing(page: &Raster, shown: Shown, window: &Raster) -> (usize, Option<String>) {
    let mut count = 0;
    let mut first = None;
    for y in 0..shown.height {
        for x in 0..shown.width {
            let (whole, part) = (
                pixel(page, shown.left + x, shown.top + y),
                pixel(window, x, y),
            );
            if whole != part {
                count += 1;
                first.get_or_insert_with(|| {
                    format!(
                        "page ({}, {}): {whole:?} against {part:?}",
                        shown.left + x,
                        shown.top + y
                    )
                });
            }
        }
    }
    (count, first)
}

/// The page drawn whole, which holds every mark.
fn whole(list: &DisplayList) -> Raster {
    let page = CpuRasterizer::new()
        .with_strips(1)
        .rasterize(list, target())
        .expect("the page draws");
    let marked = page
        .data
        .as_chunks::<4>()
        .0
        .iter()
        .filter(|pixel| **pixel != [255; 4])
        .count();
    assert!(marked > 400, "the page holds {marked} marked pixels");
    page
}

/// Every window one, two and three rows tall starting about each cut row, and as many columns wide
/// about each cut column, is the page's pixels there.
#[test]
fn a_window_s_first_row_and_column_hold_the_page_s_hairlines() {
    windows_hold_the_page(&page(&[]));
}

/// A dashed hairline's dashes, cut in the path's own space, are each the page's in every window
/// about a cut (ADR 5701).
#[test]
fn a_window_s_first_row_and_column_hold_the_page_s_dashed_hairlines() {
    windows_hold_the_page(&page(&DASH));
}

/// Every window of [`a_window_s_first_row_and_column_hold_the_page_s_hairlines`] is `list`'s page
/// there.
fn windows_hold_the_page(list: &DisplayList) {
    let page = whole(list);
    let mut moved = Vec::new();
    for &cut in &CUTS {
        for start in cut - 3..cut + 3 {
            for size in 1..=3 {
                let windows = [
                    Shown {
                        left: 0,
                        top: start,
                        width: WIDE,
                        height: size,
                    },
                    Shown {
                        left: start,
                        top: 0,
                        width: size,
                        height: TALL,
                    },
                ];
                for shown in windows {
                    let window = CpuRasterizer::new()
                        .with_strips(1)
                        .rasterize_window(list, target(), shown)
                        .expect("the window draws");
                    let (count, first) = differing(&page, shown, &window);
                    if count > 0 {
                        moved.push(format!("{shown:?}: {count}, {}", first.unwrap_or_default()));
                    }
                }
            }
        }
    }
    assert!(
        moved.is_empty(),
        "{} windows are not the page:\n{}",
        moved.len(),
        moved.join("\n")
    );
}

/// The page cut into strips at every row about each cut is the page drawn whole.
#[test]
fn a_strip_s_first_row_holds_the_page_s_hairlines() {
    strips_hold_the_page(&page(&[]));
}

/// A dashed hairline's dashes are each the page's in every division about a cut (ADR 5701).
#[test]
fn a_strip_s_first_row_holds_the_page_s_dashed_hairlines() {
    strips_hold_the_page(&page(&DASH));
}

/// Every division of [`a_strip_s_first_row_holds_the_page_s_hairlines`] is `list`'s page.
fn strips_hold_the_page(list: &DisplayList) {
    let page = whole(list);
    let mut moved = Vec::new();
    for &cut in &CUTS {
        for row in cut - 3..cut + 3 {
            let strips = CpuRasterizer::new()
                .with_cuts(&[0, row, TALL])
                .rasterize(list, target())
                .expect("the strips draw");
            let all = Shown {
                left: 0,
                top: 0,
                width: WIDE,
                height: TALL,
            };
            let (count, first) = differing(&page, all, &strips);
            if count > 0 {
                moved.push(format!(
                    "cut at {row}: {count}, {}",
                    first.unwrap_or_default()
                ));
            }
        }
    }
    assert!(
        moved.is_empty(),
        "{} divisions are not the page:\n{}",
        moved.len(),
        moved.join("\n")
    );
}
