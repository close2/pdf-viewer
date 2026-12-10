//! A fill and a clip sharing an edge in a window's first column — ISO 32000-2 §10.7.4, ADR 5983.
//!
//! # What the expected values come from
//!
//! §10.7.4 identifies a pixel by its device coordinates alone ("Pixel boundaries always fall on
//! integer coordinates in device space"), so a window of a page whose corner is a whole number of
//! the page's pixels owes, pixel for pixel, what the page drawn whole has there (ADR 2132). No
//! renderer enters the expected value: the window is compared with the same rectangle of the page
//! drawn whole, and with a wider window holding it, byte for byte.
//!
//! # The construction
//!
//! `poppler-57-0.pdf` (a map at a quarter of its size) bisected to two of its 562 896 commands: a
//! white rectangle whose right edge is at device x 210.4725, and a small polygon crossing that same
//! edge under a clip that is the same rectangle. Either alone draws the window as the page; the two
//! together part by one level in one channel at one pixel of column 210, the first column of a
//! window whose corner is there.

#![expect(
    clippy::expect_used,
    clippy::arithmetic_side_effects,
    reason = "test code: a panic with a message is the intended failure mode, and the arithmetic \
              is over rasters this file sized itself"
)]

use std::sync::Arc;

use pdf_render::{
    BlendMode, Clip, Color, Command, DisplayList, FillRule, Paint, Path, PathCommand, Point,
    Raster, Size, TargetSpec, Transform,
};
use render_cpu::{CpuRasterizer, Shown};

/// The page `poppler-57-0.pdf` states, in its units.
const PAGE: (f32, f32) = (3370.39, 2383.94);

/// The scale its four pixels differ at.
const SCALE: f32 = 0.25;

/// The rectangle of the white fill, and of the clip with the same right edge.
fn rectangle(top: f32) -> Path {
    let mut path = Path::new();
    path.push(PathCommand::MoveTo(Point::new(63.65, 800.788)));
    path.push(PathCommand::LineTo(Point::new(841.89, 800.788)));
    path.push(PathCommand::LineTo(Point::new(841.89, top)));
    path.push(PathCommand::LineTo(Point::new(63.65, top)));
    path.push(PathCommand::Close);
    path
}

/// The document's two commands, as its display list states them.
fn the_page() -> DisplayList {
    let mut list = DisplayList::new(Size::new(PAGE.0, PAGE.1));
    list.push(Command::Fill {
        path: Arc::new(rectangle(1640.897)),
        transform: Transform::IDENTITY,
        fill_rule: FillRule::NonZero,
        paint: Paint::Solid(Color::WHITE),
        clip: None,
        mask: None,
        blend: BlendMode::Normal,
    });
    let clip = list
        .add_clip(Clip {
            path: rectangle(1642.678),
            transform: Transform::IDENTITY,
            fill_rule: FillRule::NonZero,
            parent: None,
        })
        .expect("a clip");
    let mut polygon = Path::new();
    for (index, (x, y)) in [
        (0.0, 0.0),
        (-2.4, -0.72),
        (-2.4, -0.96),
        (-2.4, -1.2),
        (-4.8, -1.92),
        (-6.72, 3.84),
        (0.0, 6.24),
    ]
    .into_iter()
    .enumerate()
    {
        let point = Point::new(x, y);
        polygon.push(if index == 0 {
            PathCommand::MoveTo(point)
        } else {
            PathCommand::LineTo(point)
        });
    }
    list.push(Command::Fill {
        path: Arc::new(polygon),
        transform: Transform::new(1.0, 0.0, 0.0, 1.0, 843.169_4, 1_500.497_3),
        fill_rule: FillRule::EvenOdd,
        paint: Paint::Solid(Color {
            r: 0.25,
            g: 0.32,
            b: 0.33,
            a: 1.0,
        }),
        clip: Some(clip),
        mask: None,
        blend: BlendMode::Normal,
    });
    list
}

/// The pixels of `window` that differ from the same pixels of `reference`.
fn parted(
    reference: (&Raster, Shown),
    window: (&Raster, Shown),
) -> Vec<(u32, u32, [u8; 4], [u8; 4])> {
    let pixel = |raster: &Raster, x: u32, y: u32| -> [u8; 4] {
        let at = ((y * raster.width + x) * 4) as usize;
        raster.data[at..at + 4].try_into().expect("four bytes")
    };
    let (outer, around) = reference;
    let (inner, shown) = window;
    let mut found = Vec::new();
    for y in 0..shown.height {
        for x in 0..shown.width {
            let (page_x, page_y) = (shown.left + x, shown.top + y);
            let a = pixel(outer, page_x - around.left, page_y - around.top);
            let b = pixel(inner, x, y);
            if a != b {
                found.push((page_x, page_y, a, b));
            }
        }
    }
    found
}

/// **A window whose first column holds the fill's and the clip's shared edge is the page's
/// pixels there**: drawn whole, as a wider window, and as the window, the three agree.
#[test]
fn a_clip_edge_in_a_window_s_first_column_draws_the_page_s_levels() {
    let list = the_page();
    let target = TargetSpec::for_page(&list, SCALE, 1 << 30).expect("a target");
    let whole = Shown {
        left: 0,
        top: 0,
        width: target.width,
        height: target.height,
    };
    let wider = Shown {
        left: 200,
        top: 180,
        width: 30,
        height: 50,
    };
    let window = Shown {
        left: 210,
        top: 190,
        width: 4,
        height: 30,
    };
    let draw = |shown: Shown| {
        CpuRasterizer::new()
            .rasterize_window(&list, target, shown)
            .expect("drawn")
    };
    let (page, around, inside) = (draw(whole), draw(wider), draw(window));
    let against_page = parted((&page, whole), (&inside, window));
    let against_wider = parted((&around, wider), (&inside, window));
    let wider_against_page = parted((&page, whole), (&around, wider));
    assert!(
        against_page.is_empty() && against_wider.is_empty() && wider_against_page.is_empty(),
        "the window against the page {against_page:?}, against the wider window \
         {against_wider:?}, the wider window against the page {wider_against_page:?}"
    );
}

/// **A rectangle with a column or two inside a window, cut by the window's edge, states those
/// columns as the page does** — the construction the map frame above is one case of: the
/// rectangle converter's narrow branch takes a rectangle clipped to one column inside the surface
/// and states it from the clipped edge, a level from the page. One black rectangle reaching left
/// out of each window whose first column holds its right edge, and one reaching right out of each
/// window whose last column holds its left edge, each window to the page.
#[test]
fn a_rectangle_cut_to_a_column_by_a_window_states_the_page_s_column() {
    let mut list = DisplayList::new(Size::new(PAGE.0, PAGE.1));
    for (left, right) in [(63.65, 841.89), (841.89, 1641.5)] {
        let mut path = Path::new();
        path.push(PathCommand::MoveTo(Point::new(left, 300.0)));
        path.push(PathCommand::LineTo(Point::new(right, 300.0)));
        path.push(PathCommand::LineTo(Point::new(right, 400.0 + left / 10.0)));
        path.push(PathCommand::LineTo(Point::new(left, 400.0 + left / 10.0)));
        path.push(PathCommand::Close);
        list.push(Command::Fill {
            path: Arc::new(path),
            transform: Transform::IDENTITY,
            fill_rule: FillRule::NonZero,
            paint: Paint::Solid(Color::BLACK),
            clip: None,
            mask: None,
            blend: BlendMode::Normal,
        });
    }
    let target = TargetSpec::for_page(&list, SCALE, 1 << 30).expect("a target");
    let whole = Shown {
        left: 0,
        top: 0,
        width: target.width,
        height: target.height,
    };
    let page = CpuRasterizer::new()
        .rasterize_window(&list, target, whole)
        .expect("drawn");
    let mut parted_windows = Vec::new();
    // Device x 210.4725 is both rectangles' shared edge: windows from 208 to 211, and windows
    // ending at 209 to 213.
    let windows = (208..=211)
        .map(|left| (left, 215 - left))
        .chain((209..=213).map(|right| (200, right - 200)));
    for (left, width) in windows {
        let shown = Shown {
            left,
            top: 470,
            width,
            height: 30,
        };
        let window = CpuRasterizer::new()
            .rasterize_window(&list, target, shown)
            .expect("drawn");
        let found = parted((&page, whole), (&window, shown));
        if !found.is_empty() {
            parted_windows.push((left, width, found.len(), found[0]));
        }
    }
    assert!(
        parted_windows.is_empty(),
        "windows (left, width, pixels, first) that are not the page: {parted_windows:?}"
    );
}
