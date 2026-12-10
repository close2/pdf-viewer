//! A short stroke under stroke adjustment, drawn as the thinnest line with a cap, in windows
//! whose corners differ — ISO 32000-2 §10.7.4 and §10.7.5, ADR 6062.
//!
//! # What the expected values come from
//!
//! §10.7.4 identifies a pixel by its device coordinates alone ("Pixel boundaries always fall on
//! integer coordinates in device space"), so a window of a page whose corner is a whole number of
//! the page's pixels owes, pixel for pixel, what the page drawn whole has there (ADR 2132). No
//! renderer enters the expected value: each window is compared with the same pixels of the page
//! drawn whole, byte for byte.
//!
//! # The construction
//!
//! `poppler-57-0.pdf` (a map at a quarter of its size) bisected to one of its 562 896 commands: a
//! stroke 0.103 units long and 1.2 wide with a round cap under `/SA`, which §10.7.5 promotes to the
//! one-pixel line because it is under half a pixel, and which is drawn as the library's hairline in
//! device space because its matrix stretches unequally. The library draws the cap by pushing the
//! segment's ends half a pixel along its tangent, in `f32`, at the coordinates it is handed: 555.49
//! on the page, 25.49 in a window from 530. Two pixels parted by a level.

#![expect(
    clippy::expect_used,
    clippy::arithmetic_side_effects,
    reason = "test code: a panic with a message is the intended failure mode, and the arithmetic \\
              is over rasters this file sized itself"
)]

use std::sync::Arc;

use pdf_render::{
    BlendMode, Color, Command, DisplayList, LineCap, Paint, Path, PathCommand, Point, Raster, Size,
    Stroke, TargetSpec, Transform,
};
use render_cpu::{CpuRasterizer, Shown};

/// The page `poppler-57-0.pdf` states, in its units.
const PAGE: (f32, f32) = (3370.39, 2383.94);

/// The scale its pixels differ at.
const SCALE: f32 = 0.25;

/// The document's stroke, as its display list states it, under `cap`.
fn the_page(cap: LineCap) -> DisplayList {
    let mut list = DisplayList::new(Size::new(PAGE.0, PAGE.1));
    let mut path = Path::new();
    path.push(PathCommand::MoveTo(Point::new(0.0, 0.0)));
    path.push(PathCommand::LineTo(Point::new(0.103, 0.0)));
    list.push(Command::Stroke {
        path: Arc::new(path),
        transform: Transform::new(
            -0.160_591,
            0.178_355,
            0.295_649,
            0.030_323,
            2_221.944_8,
            814.098_3,
        ),
        stroke: Stroke {
            width: 1.2,
            adjust: true,
            cap,
            ..Stroke::default()
        },
        paint: Paint::Solid(Color {
            r: 0.25,
            g: 0.32,
            b: 0.33,
            a: 0.5,
        }),
        clip: None,
        mask: None,
        blend: BlendMode::Normal,
    });
    list
}

/// The pixels of `window` that differ from the same pixels of the page drawn whole.
fn parted(page: &Raster, window: (&Raster, Shown)) -> Vec<(u32, u32, [u8; 4], [u8; 4])> {
    let pixel = |raster: &Raster, x: u32, y: u32| -> [u8; 4] {
        let at = ((y * raster.width + x) * 4) as usize;
        raster.data[at..at + 4].try_into().expect("four bytes")
    };
    let (inner, shown) = window;
    let mut found = Vec::new();
    for y in 0..shown.height {
        for x in 0..shown.width {
            let (page_x, page_y) = (shown.left + x, shown.top + y);
            let a = pixel(page, page_x, page_y);
            let b = pixel(inner, x, y);
            if a != b {
                found.push((page_x, page_y, a, b));
            }
        }
    }
    found
}

/// **A capped hairline is the page's pixels in every window that holds it**, whatever the
/// window's corner: the round cap of the document, and the square cap the library pushes the
/// same way, in windows from the page's own corner to one beside the mark.
#[test]
fn a_capped_hairline_draws_the_page_s_levels_in_every_window() {
    let mut parted_windows = Vec::new();
    for cap in [LineCap::Round, LineCap::Square] {
        let list = the_page(cap);
        let target = TargetSpec::for_page(&list, SCALE, 1 << 30).expect("a target");
        let whole = Shown {
            left: 0,
            top: 0,
            width: target.width,
            height: target.height,
        };
        let draw = |shown: Shown| {
            CpuRasterizer::new()
                .rasterize_window(&list, target, shown)
                .expect("drawn")
        };
        let page = draw(whole);
        for (left, top) in [(0, 300), (450, 280), (500, 290), (530, 320), (548, 385)] {
            let shown = Shown {
                left,
                top,
                width: 575 - left,
                height: 400 - top,
            };
            let found = parted(&page, (&draw(shown), shown));
            if !found.is_empty() {
                parted_windows.push((cap, left, top, found));
            }
        }
    }
    assert!(
        parted_windows.is_empty(),
        "windows that part from the page: {parted_windows:?}"
    );
}
