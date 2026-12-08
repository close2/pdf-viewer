//! Paths stroked with a tiling pattern (ISO 32000-2 §8.7.2: "All patterns shall be treated as
//! colours") written as the stroke's `<Path>` with a tiled `VisualBrush` of the cell in its
//! `Path.Stroke` (ECMA-388 section 11.1.3: a brush "used to fill the borders according to the
//! stroke properties"; sections 13.3 and 13.4), from the record the interpretation keeps
//! (`pdf_render::TiledPart::Stroke`, ADR 5045).
//!
//! Each list is what the interpretation draws for a stroke: every lattice site the stroke's reach
//! touches is the cell's marks under `translate(i·XStep, j·YStep)` then the pattern matrix, clipped
//! to `/BBox` (§8.7.3.1), all in one isolated group shaped by an alpha mask whose one command is
//! the stroke in white (§11.5.2's shape of the stroke, §11.6.4.2). Expected values follow: one
//! brush a stroke, no fallback region, the page read back within `check::PLACED_BOUND` (ADR 4983)
//! with no mark lost.
#![expect(
    clippy::expect_used,
    reason = "test code: a fixture that does not write must fail loudly"
)]
#![expect(
    clippy::arithmetic_side_effects,
    clippy::cast_possible_truncation,
    clippy::cast_precision_loss,
    clippy::indexing_slicing,
    reason = "test fixtures: small lattice indices and offsets inside a package this test wrote"
)]

use std::sync::Arc;

use pdf_render::display_list::Clip;
use pdf_render::paint::{BlendMode, Color, Paint};
use pdf_render::{
    Command, DisplayList, FillRule, LineCap, LineJoin, Path, PathCommand, Point, Rect, Size,
    SoftMask, SoftMaskKind, Stroke, TargetSpec, TiledFill, TiledPart, TilingMark, Transform,
};
use print_job::check;
use print_job::ticket::Ticket;
use print_job::xps::{self, Limits, PageToWrite, Written};

fn rectangle(x0: f32, y0: f32, x1: f32, y1: f32) -> Path {
    let mut path = Path::new();
    path.push(PathCommand::MoveTo(Point::new(x0, y0)));
    path.push(PathCommand::LineTo(Point::new(x1, y0)));
    path.push(PathCommand::LineTo(Point::new(x1, y1)));
    path.push(PathCommand::LineTo(Point::new(x0, y1)));
    path.push(PathCommand::Close);
    path
}

/// A tiling pattern as the interpretation places it.
struct Pattern {
    matrix: Transform,
    step: (f32, f32),
    bbox: [f32; 4],
    marks: Vec<(Path, Color)>,
}

const RED: Color = Color {
    r: 0.8,
    g: 0.1,
    b: 0.1,
    a: 1.0,
};
const BLUE: Color = Color {
    r: 0.1,
    g: 0.2,
    b: 0.7,
    a: 1.0,
};

/// A coloured cell whose box is its step, at a rotated and scaled pattern matrix.
fn pattern() -> Pattern {
    Pattern {
        matrix: Transform::new(0.8, 0.3, -0.3, 0.8, 3.0, 5.0),
        step: (6.0, 6.0),
        bbox: [0.0, 0.0, 6.0, 6.0],
        marks: vec![
            (rectangle(0.5, 0.5, 2.5, 2.5), RED),
            (rectangle(2.8, 3.0, 5.2, 5.4), BLUE),
        ],
    }
}

fn target(list: &DisplayList, dpi: f32) -> TargetSpec {
    TargetSpec::for_page(list, dpi / 72.0, 1 << 26).expect("a small page has a target")
}

/// The page written with a path's tiled brush asked for (ADR 5062).
fn written(list: &DisplayList, tiled_fills: &[TiledFill], dpi: f32) -> Written {
    xps::write(
        &[PageToWrite {
            list,
            target: target(list, dpi),
            glyphs: &[],
            tiled_fills,
            images: &[],
            colours: &[],
        }],
        &Ticket::default(),
        &xps::Options {
            tiled_paths_as_brushes: true,
            ..xps::Options::default()
        },
    )
    .expect("the job writes")
}

/// The markup of the one page of `package`.
fn page_markup(package: &[u8]) -> String {
    use std::io::Read as _;
    let mut markup = String::new();
    let mut at = 0;
    let word = |at: usize| u16::from_le_bytes([package[at], package[at + 1]]);
    let long = |at: usize| u32::from_le_bytes(package[at..at + 4].try_into().expect("four bytes"));
    while at + 30 <= package.len() && long(at) == 0x0403_4b50 {
        let method = word(at + 8);
        let compressed = long(at + 18) as usize;
        let name_length = usize::from(word(at + 26));
        let name = String::from_utf8_lossy(&package[at + 30..at + 30 + name_length]).into_owned();
        let body = &package[at + 30 + name_length..at + 30 + name_length + compressed];
        if name.to_ascii_lowercase().ends_with(".fpage") {
            if method == 8 {
                flate2::read::DeflateDecoder::new(body)
                    .read_to_string(&mut markup)
                    .expect("the page inflates");
            } else {
                markup.push_str(&String::from_utf8_lossy(body));
            }
        }
        at += 30 + name_length + compressed;
    }
    markup
}

/// An open zig-zag, so that the stroke has joins and two ends.
fn zig_zag() -> Arc<Path> {
    let mut path = Path::new();
    path.push(PathCommand::MoveTo(Point::new(0.0, 0.0)));
    path.push(PathCommand::LineTo(Point::new(30.0, 40.0)));
    path.push(PathCommand::LineTo(Point::new(60.0, 5.0)));
    path.push(PathCommand::LineTo(Point::new(90.0, 45.0)));
    Arc::new(path)
}

fn pen(width: f32, join: LineJoin, cap: LineCap) -> Stroke {
    Stroke {
        width,
        join,
        cap,
        ..Stroke::default()
    }
}

/// `outline` under `transform` stroked with `stroke` in `pattern` on a 200 by 100 page, as the
/// interpretation draws it, with the record of what the tiling expanded.
fn tiled_stroke(
    pattern: &Pattern,
    outline: &Arc<Path>,
    transform: Transform,
    stroke: &Stroke,
) -> (DisplayList, Vec<TiledFill>) {
    let mut list = DisplayList::new(Size::new(200.0, 100.0));
    list.set_content_clip(Rect::from_corners(
        Point::new(0.0, 0.0),
        Point::new(200.0, 100.0),
    ));
    let into_pattern = pattern.matrix.invert().expect("the matrix is invertible");
    let reach = pdf_render::stroked_bounds(outline, stroke, transform)
        .expect("a stroke with a reach")
        .mapped(into_pattern);
    let [b0, c0, b1, c1] = pattern.bbox;
    let (sx, sy) = pattern.step;
    let columns =
        ((reach.min.x - b1) / sx).floor() as i32..=((reach.max.x - b0) / sx).ceil() as i32;
    let rows = ((reach.min.y - c1) / sy).floor() as i32..=((reach.max.y - c0) / sy).ceil() as i32;
    let first = (*columns.start(), *rows.start());
    let mut tiles = Vec::new();
    let mut cell_end = None;
    for row in rows.clone() {
        for column in columns.clone() {
            let site =
                Transform::translate(column as f32 * sx, row as f32 * sy).then(pattern.matrix);
            let cut = list
                .add_clip(Clip {
                    path: rectangle(b0, c0, b1, c1),
                    transform: site,
                    fill_rule: FillRule::NonZero,
                    parent: None,
                })
                .expect("a clip");
            for (path, colour) in &pattern.marks {
                tiles.push(Command::Fill {
                    path: Arc::new(path.clone()),
                    transform: site,
                    fill_rule: FillRule::NonZero,
                    paint: Paint::Solid(*colour),
                    clip: Some(cut),
                    mask: None,
                    blend: BlendMode::Normal,
                });
            }
            if (column, row) == first {
                cell_end = Some(tiles.len());
            }
        }
    }
    let cell: Arc<[Command]> = tiles[..cell_end.expect("the first site is drawn")].into();
    let shape = list
        .add_soft_mask(SoftMask {
            commands: vec![Command::Stroke {
                path: Arc::clone(outline),
                transform,
                stroke: stroke.clone(),
                paint: Paint::Solid(Color::WHITE),
                clip: None,
                mask: None,
                blend: BlendMode::Normal,
            }],
            kind: SoftMaskKind::Alpha,
            transfer: None,
            luminance: None,
            black: None,
        })
        .expect("a mask");
    list.push(Command::Group {
        commands: tiles,
        alpha: 1.0,
        clip: None,
        mask: Some(shape),
        blend: BlendMode::Normal,
        isolated: true,
        knockout: false,
        alpha_is_shape: true,
        blending: None,
    });
    let fills = vec![TiledFill {
        outline: Arc::clone(outline),
        transform,
        part: TiledPart::Stroke {
            stroke: stroke.clone(),
            shape,
        },
        tiling: Arc::new(TilingMark {
            commands: 0..list.command_count(),
            region_clip: None,
            cell,
            matrix: pattern.matrix,
            step: pattern.step,
            site: (first.0 as f32 * sx, first.1 as f32 * sy),
            bbox: Some(pattern.bbox),
        }),
    }];
    (list, fills)
}

/// The stroke written as one brush in `Path.Stroke` and read back within the placed bound, no mark
/// lost.
fn one_brush_within_the_bound(list: &DisplayList, fills: &[TiledFill], dpi: f32) {
    let written = written(list, fills, dpi);
    assert!(written.fallbacks.is_empty(), "{:?}", written.fallbacks);
    let markup = page_markup(&written.package);
    assert_eq!(
        markup.matches("TileMode=\"Tile\"").count(),
        1,
        "one brush for the stroke"
    );
    assert_eq!(markup.matches("<Path.Stroke>").count(), 1, "{markup}");
    let read = xps::read(&written.package, &Limits::default()).expect("the package reads");
    let compared = check::read_back(list, &read[0], target(list, dpi)).expect("both draw");
    assert!(compared.within_placed_bound(), "{compared:?}");
    assert!(compared.keeps_every_placed_mark(), "{compared:?}");
    assert!(compared.inked > 0, "the fixture drew something");
}

/// A thick zig-zag with mitred joins and round ends: `Path.Stroke` holds the brush.
#[test]
fn a_path_stroked_with_a_tiling_is_one_tiled_brush_in_its_stroke() {
    let (list, fills) = tiled_stroke(
        &pattern(),
        &zig_zag(),
        Transform::new(1.5, 0.0, 0.0, 1.5, 30.0, 10.0),
        &pen(9.0, LineJoin::Miter, LineCap::Round),
    );
    one_brush_within_the_bound(&list, &fills, 150.0);
}

/// Bevelled joins and flat ends under a turned and sheared transform.
#[test]
fn a_turned_stroke_with_a_tiling_is_one_tiled_brush_in_its_stroke() {
    let (list, fills) = tiled_stroke(
        &pattern(),
        &zig_zag(),
        Transform::new(1.2, 0.4, -0.3, 1.1, 50.0, 15.0),
        &pen(7.0, LineJoin::Bevel, LineCap::Butt),
    );
    one_brush_within_the_bound(&list, &fills, 150.0);
}

/// A tile under ADR 4982's two device pixels keeps its tiles, as a fill's does.
#[test]
fn a_tiled_stroke_under_the_bound_keeps_its_tiles() {
    let mut small = pattern();
    small.matrix = Transform::new(0.1, 0.0, 0.0, 0.1, 0.0, 0.0);
    let (list, fills) = tiled_stroke(
        &small,
        &zig_zag(),
        Transform::new(1.0, 0.0, 0.0, 1.0, 30.0, 10.0),
        &pen(6.0, LineJoin::Round, LineCap::Round),
    );
    let written = written(&list, &fills, 72.0);
    assert_eq!(
        page_markup(&written.package)
            .matches("TileMode=\"Tile\"")
            .count(),
        0
    );
    let read = xps::read(&written.package, &Limits::default()).expect("the package reads");
    let compared = check::read_back(&list, &read[0], target(&list, 72.0)).expect("both draw");
    assert!(compared.within_bound(), "{compared:?}");
}

/// A record whose shape is not the stroke it names — another width — keeps the tiles (ADR 4981
/// point 2's check, ADR 5045).
#[test]
fn a_stroke_record_the_shape_does_not_match_keeps_the_tiles() {
    let (list, mut fills) = tiled_stroke(
        &pattern(),
        &zig_zag(),
        Transform::new(1.5, 0.0, 0.0, 1.5, 30.0, 10.0),
        &pen(9.0, LineJoin::Miter, LineCap::Round),
    );
    if let TiledPart::Stroke { stroke, .. } = &mut fills[0].part {
        stroke.width = 4.0;
    }
    let written = written(&list, &fills, 150.0);
    assert_eq!(
        page_markup(&written.package)
            .matches("TileMode=\"Tile\"")
            .count(),
        0
    );
    let read = xps::read(&written.package, &Limits::default()).expect("the package reads");
    let compared = check::read_back(&list, &read[0], target(&list, 150.0)).expect("both draw");
    assert!(compared.within_bound(), "{compared:?}");
}

/// A stroke mitred at one join and bevelled at another by §8.4.3.5's limit is its outline filled
/// where solid (ADR 4894). Under a tiling the interpretation draws its tiles in one group shaped
/// by the stroke's mask (§11.5.2), so a pixel of the outline's coverage `k` under two tiles of
/// coverage `a` and `b` is `k·(1 − (1 − a)(1 − b))`: the outline is written as section 13.8's
/// `OpacityMask` over a canvas whose path, past the outline's device bounds, the brush fills,
/// which is that product (ADR 5095), and the page reads back within the level.
#[test]
fn a_mixed_mitre_stroke_with_a_tiling_is_its_outline_masking_the_brush() {
    let mut path = Path::new();
    path.push(PathCommand::MoveTo(Point::new(0.0, 0.0)));
    path.push(PathCommand::LineTo(Point::new(60.0, 0.0)));
    path.push(PathCommand::LineTo(Point::new(0.0, 8.0)));
    path.push(PathCommand::LineTo(Point::new(0.0, 45.0)));
    let stroke = Stroke {
        miter_limit: 2.0,
        ..pen(5.0, LineJoin::Miter, LineCap::Butt)
    };
    let (list, fills) = tiled_stroke(
        &pattern(),
        &Arc::new(path),
        Transform::new(1.5, 0.0, 0.0, 1.5, 30.0, 10.0),
        &stroke,
    );
    let written = written(&list, &fills, 150.0);
    let markup = page_markup(&written.package);
    assert_eq!(markup.matches("TileMode=\"Tile\"").count(), 1, "{markup}");
    assert_eq!(
        markup.matches("<Canvas.OpacityMask>").count(),
        1,
        "{markup}"
    );
    let read = xps::read(&written.package, &Limits::default()).expect("the package reads");
    let compared = check::read_back(&list, &read[0], target(&list, 150.0)).expect("both draw");
    assert!(
        compared.within_bound() && compared.keeps_every_mark(),
        "{compared:?}"
    );
}
