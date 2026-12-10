//! A stroke fitted under `/SA` is fitted to the page's pixel boundaries on every surface — ISO
//! 32000-2 §10.7.5 and §10.7.4, ADR 5701.
//!
//! # What the expected values come from
//!
//! §10.7.5's automatic stroke adjustment moves a stroke so that its edges fall on pixel
//! boundaries, and §10.7.4 places those boundaries on the device grid alone:
//!
//! > Pixel boundaries always fall on integer coordinates in device space.
//!
//! A strip and a window are rectangles of the page's own device grid whose corners are whole
//! pixels, so the boundaries a stroke is fitted to are the page's in each of them, and every pixel
//! of one owes what the page drawn whole has there. No renderer enters the expected value: each
//! test draws the page whole and compares every division of it with the same pixels of it, byte
//! for byte.
//!
//! # What the marks are
//!
//! Short strokes along the device axes under `/SA`, a fraction of a pixel long, under a matrix
//! whose two scales differ in the fifth decimal place, as `poppler-57-0.pdf`'s hatching at 0.25
//! is: §8.4.3.2's thinnest line, fitted to a pixel's width. A fit asked under the surface's matrix,
//! whose translation holds the surface's corner, rounded every fitted vertex at that magnitude,
//! and a mark so moved by an `ulp` could be measured at another area or taken by another
//! construction in a strip or a window.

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
const WIDE: u32 = 240;

/// The page's height in pixels: tall enough that a mark's rows, and the corners of the surfaces
/// above it, are at the magnitude a page's are.
const TALL: u32 = 600;

/// The page drawn at a quarter of a unit a pixel, flipped as `TargetSpec::for_page` flips a page.
fn target() -> TargetSpec {
    TargetSpec {
        width: WIDE,
        height: TALL,
        transform: Transform::new(0.25, 0.0, 0.0, -0.25, 0.0, TALL as f32),
    }
}

/// A stroke under `/SA` from `(0, 0)` to `to`, a fraction of a pixel along one device axis, set
/// at the page point `at` under scales that differ in the fifth decimal place.
fn adjusted(at: (f32, f32), to: (f32, f32)) -> Command {
    let mut path = Path::new();
    path.push(PathCommand::MoveTo(Point::new(0.0, 0.0)));
    path.push(PathCommand::LineTo(Point::new(to.0, to.1)));
    Command::Stroke {
        path: Arc::new(path),
        transform: Transform::new(1.000_001_4, 0.0, 0.0, 1.000_078_4, at.0, at.1),
        stroke: Stroke {
            width: 0.072,
            adjust: true,
            cap: LineCap::Round,
            join: LineJoin::Round,
            miter_limit: 10.0,
            dash_array: Vec::new(),
            dash_phase: 0.0,
        },
        paint: Paint::Solid(Color {
            r: 0.25,
            g: 0.32,
            b: 0.33,
            a: 1.0,
        }),
        clip: None,
        mask: None,
        blend: BlendMode::Normal,
    }
}

/// Marks spread over a band of the page's rows at fractions of a pixel, along each axis and in
/// both directions, the first of them `poppler-57-0.pdf`'s own.
fn page() -> DisplayList {
    let mut list = DisplayList::new(Size::new(WIDE as f32 * 4.0, TALL as f32 * 4.0));
    list.push(adjusted((887.7754, 1236.3191), (-0.24, 0.0)));
    let along: [(f32, f32); 4] = [(-0.24, 0.0), (0.24, 0.0), (0.0, 1.2), (0.0, -0.48)];
    for index in 0..96u16 {
        let step = f32::from(index);
        let x = 600.0 + (step * 7.31) % 300.0;
        let y = 1100.0 + (step * 3.77 + step * step * 0.013) % 300.0;
        list.push(adjusted((x, y), along[usize::from(index) % along.len()]));
    }
    list
}

/// The pixel at `(x, y)` of `raster`.
fn pixel(raster: &Raster, x: u32, y: u32) -> [u8; 4] {
    let at = ((y * raster.width + x) * 4) as usize;
    raster.data[at..at + 4].try_into().expect("four bytes")
}

/// The pixels of `part` that are not the page's at `shown`, with the first of them.
fn differing(page: &Raster, shown: Shown, part: &Raster) -> (usize, Option<String>) {
    let mut count = 0;
    let mut first = None;
    for y in 0..shown.height {
        for x in 0..shown.width {
            let (whole, drawn) = (
                pixel(page, shown.left + x, shown.top + y),
                pixel(part, x, y),
            );
            if whole != drawn {
                count += 1;
                first.get_or_insert_with(|| {
                    format!(
                        "page ({}, {}): {whole:?} against {drawn:?}",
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
    assert!(marked > 100, "the page holds {marked} marked pixels");
    page
}

/// A window from every row and every column to the page's far edge is the page's pixels there.
#[test]
fn a_window_fits_an_adjusted_stroke_to_the_page_s_pixels() {
    let list = page();
    let page = whole(&list);
    let mut moved = Vec::new();
    let windows = (1..TALL)
        .map(|top| Shown {
            left: 0,
            top,
            width: WIDE,
            height: TALL - top,
        })
        .chain((1..WIDE).map(|left| Shown {
            left,
            top: 0,
            width: WIDE - left,
            height: TALL,
        }));
    for shown in windows {
        let window = CpuRasterizer::new()
            .with_strips(1)
            .rasterize_window(&list, target(), shown)
            .expect("the window draws");
        let (count, first) = differing(&page, shown, &window);
        if count > 0 {
            moved.push(format!("{shown:?}: {count}, {}", first.unwrap_or_default()));
        }
    }
    assert!(
        moved.is_empty(),
        "{} windows are not the page:\n{}",
        moved.len(),
        moved.join("\n")
    );
}

/// The page cut into two strips at every row is the page drawn whole.
#[test]
fn a_strip_fits_an_adjusted_stroke_to_the_page_s_pixels() {
    let list = page();
    let page = whole(&list);
    let all = Shown {
        left: 0,
        top: 0,
        width: WIDE,
        height: TALL,
    };
    let mut moved = Vec::new();
    for row in 1..TALL {
        let strips = CpuRasterizer::new()
            .with_cuts(&[0, row, TALL])
            .rasterize(&list, target())
            .expect("the strips draw");
        let (count, first) = differing(&page, all, &strips);
        if count > 0 {
            moved.push(format!(
                "cut at {row}: {count}, {}",
                first.unwrap_or_default()
            ));
        }
    }
    assert!(
        moved.is_empty(),
        "{} divisions are not the page:\n{}",
        moved.len(),
        moved.join("\n")
    );
}
