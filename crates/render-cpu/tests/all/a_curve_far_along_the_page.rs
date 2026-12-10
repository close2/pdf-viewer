//! A measured mark a window's edge cuts is the page's in the window — ISO 32000-2 §10.7.4, ADR
//! 5798.
//!
//! # What the expected values come from
//!
//! §10.7.4 identifies a pixel by its device coordinates alone:
//!
//! > Pixel boundaries always fall on integer coordinates in device space.
//!
//! A window is a rectangle of the page's own device grid whose corner is a whole pixel, so every
//! pixel of it owes what the page drawn whole has there. No renderer enters the expected value:
//! the test draws the page and each window and compares them byte for byte.
//!
//! # What the mark is
//!
//! `evince-1013-0.pdf`'s stroke, one unit wide, curving across 21 000 device pixels and climbing
//! a few rows as it goes: inside `render_cpu`'s measured range, so its coverage is the exact
//! area, and so shallow that one row's crossing runs hundreds of columns. A window whose edge
//! cuts such a crossing measured it from the window's edge — a running sum begun there, and the
//! crossing split there — and a pixel 560 columns inside the window read a level off the page's.

#![expect(
    clippy::arithmetic_side_effects,
    clippy::cast_precision_loss,
    reason = "test code: the arithmetic and the casts are over rasters this file sized itself, \
              every count of which is exact in f32"
)]

use std::sync::Arc;

use pdf_render::{
    BlendMode, Color, Command, DisplayList, LineCap, LineJoin, Paint, Path, PathCommand, Point,
    Raster, Size, Stroke, TargetSpec, Transform,
};
use render_cpu::{CpuRasterizer, Shown};

/// The page's width and height in pixels, `evince-1013-0.pdf`'s at 1:1.
const PAGE: (u32, u32) = (136_005, 1_453);

/// The stroke's path as the page states it.
fn curve() -> Arc<Path> {
    let mut path = Path::new();
    path.push(PathCommand::MoveTo(Point::new(30_496.055, 282.352)));
    path.push(PathCommand::CurveTo(
        Point::new(30_406.734, 286.887),
        Point::new(30_266.3, 293.348),
        Point::new(30_144.598, 296.0),
    ));
    path.push(PathCommand::CurveTo(
        Point::new(27_874.91, 345.48),
        Point::new(11_982.121, 275.645),
        Point::new(9_712.598, 332.0),
    ));
    path.push(PathCommand::CurveTo(
        Point::new(9_608.934, 334.574),
        Point::new(9_489.738, 340.785),
        Point::new(9_411.555, 345.301),
    ));
    Arc::new(path)
}

/// The page: the stroke, drawn under the page's own flip twice over, as the document states it.
fn page() -> (DisplayList, TargetSpec) {
    let (wide, tall) = PAGE;
    let flip = Transform::new(1.0, 0.0, 0.0, -1.0, 0.0, tall as f32);
    let mut list = DisplayList::new(Size::new(wide as f32, tall as f32));
    list.push(Command::Stroke {
        path: curve(),
        transform: flip,
        stroke: Stroke {
            width: 1.0,
            adjust: false,
            cap: LineCap::Butt,
            join: LineJoin::Miter,
            miter_limit: 10.0,
            dash_array: Vec::new(),
            dash_phase: 0.0,
        },
        paint: Paint::Solid(Color::BLACK),
        clip: None,
        mask: None,
        blend: BlendMode::Normal,
    });
    let target = TargetSpec {
        width: wide,
        height: tall,
        transform: flip,
    };
    (list, target)
}

/// The pixels of `part`, drawn at `shown`, that are not `reach`'s, which was drawn at the page's
/// corner — with the first of them.
fn differing(reach: &Raster, shown: Shown, part: &Raster) -> (usize, Option<String>) {
    let mut count = 0;
    let mut first = None;
    for y in 0..shown.height {
        for x in 0..shown.width {
            let at = (((shown.top + y) * reach.width + shown.left + x) * 4) as usize;
            let own = ((y * part.width + x) * 4) as usize;
            let (whole, own) = (&reach.data[at..at + 4], &part.data[own..own + 4]);
            if whole != own {
                count += 1;
                first.get_or_insert_with(|| {
                    format!(
                        "page ({}, {}): {whole:?} against {own:?}",
                        shown.left + x,
                        shown.top + y
                    )
                });
            }
        }
    }
    (count, first)
}

/// Windows whose left and right edges cut the curve's shallow crossings hold the page's pixels.
///
/// The page is drawn as a window at its own corner reaching past every window below, which the
/// page drawn whole is on those pixels: no edge of it cuts the curve.
#[test]
fn a_window_cutting_a_shallow_curve_holds_the_page_s_pixels() {
    let (list, target) = page();
    let reach = Shown {
        left: 0,
        top: 0,
        width: 31_000,
        height: 360,
    };
    let whole = CpuRasterizer::new()
        .with_strips(1)
        .rasterize_window(&list, target, reach)
        .expect("the page draws");
    let mut moved = Vec::new();
    for (left, width) in [
        (27_202, 3_700),
        (27_202, 600),
        (12_345, 6_789),
        (20_001, 9_999),
    ] {
        let shown = Shown {
            left,
            top: 208,
            width,
            height: 150,
        };
        let part = CpuRasterizer::new()
            .with_strips(1)
            .rasterize_window(&list, target, shown)
            .expect("the window draws");
        let (count, first) = differing(&whole, shown, &part);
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
