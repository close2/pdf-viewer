//! Paths, not glyphs, filled with a tiling pattern (ISO 32000-2 §8.7.3) written as the path filled
//! with a tiled `VisualBrush` of the cell (ECMA-388 sections 13.3 and 13.4), from the record the
//! interpretation keeps of what the tiling expanded (`pdf_render::TiledFill`, ADR 5031).
//!
//! Each list is what the interpretation draws: a clip of the path's interior under its own rule
//! (§8.5.3.3), and every lattice site the path reaches is the cell's marks under
//! `translate(i·XStep, j·YStep)` then the pattern matrix, each site clipped to `/BBox` (§8.7.3.1:
//! "These boundaries shall be used to clip the pattern cell"); the side table names the first
//! site's commands as the cell. Expected values follow from those clauses: one brush a path, no
//! fallback region, and the page read back within `check::PLACED_BOUND` (ADR 4983) with no mark
//! lost.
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
    Command, DisplayList, FillRule, Path, PathCommand, Point, Rect, Size, TargetSpec, TiledFill,
    TilingMark, Transform,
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

/// A ring: an outer square and an inner one drawn the same way round, so that the hole is a hole
/// under the even-odd rule only (§8.5.3.3.3) and the two rules paint different regions.
fn ring() -> Arc<Path> {
    let mut path = rectangle(0.0, 0.0, 60.0, 40.0);
    for command in rectangle(20.0, 12.0, 40.0, 28.0).commands() {
        path.push(*command);
    }
    Arc::new(path)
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

/// `outline` under `transform` and `rule` filled with `pattern` on a 200 by 100 page, as the
/// interpretation draws it, with the record of what the tiling expanded.
fn tiled_path(
    pattern: &Pattern,
    outline: &Arc<Path>,
    transform: Transform,
    rule: FillRule,
) -> (DisplayList, Vec<TiledFill>) {
    let mut list = DisplayList::new(Size::new(200.0, 100.0));
    list.set_content_clip(Rect::from_corners(
        Point::new(0.0, 0.0),
        Point::new(200.0, 100.0),
    ));
    let into_pattern = pattern.matrix.invert().expect("the matrix is invertible");
    let region = list
        .add_clip(Clip {
            path: outline.as_ref().clone(),
            transform,
            fill_rule: rule,
            parent: None,
        })
        .expect("a clip");
    let reach = outline
        .hull()
        .expect("an outline")
        .mapped(transform)
        .mapped(into_pattern);
    let [b0, c0, b1, c1] = pattern.bbox;
    let (sx, sy) = pattern.step;
    let columns =
        ((reach.min.x - b1) / sx).floor() as i32..=((reach.max.x - b0) / sx).ceil() as i32;
    let rows = ((reach.min.y - c1) / sy).floor() as i32..=((reach.max.y - c0) / sy).ceil() as i32;
    let first = (*columns.start(), *rows.start());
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
                    parent: Some(region),
                })
                .expect("a clip");
            for (path, colour) in &pattern.marks {
                list.push(Command::Fill {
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
                cell_end = Some(list.command_count());
            }
        }
    }
    let cell_end = cell_end.expect("the first site is drawn");
    let cell: Arc<[Command]> = list.commands()[..cell_end].into();
    let fills = vec![TiledFill {
        outline: Arc::clone(outline),
        transform,
        part: pdf_render::TiledPart::Fill(rule),
        tiling: Arc::new(TilingMark {
            commands: 0..list.command_count(),
            region_clip: Some(region),
            cell,
            matrix: pattern.matrix,
            step: pattern.step,
            site: (first.0 as f32 * sx, first.1 as f32 * sy),
            bbox: Some(pattern.bbox),
        }),
    }];
    (list, fills)
}

fn target(list: &DisplayList, dpi: f32) -> TargetSpec {
    TargetSpec::for_page(list, dpi / 72.0, 1 << 26).expect("a small page has a target")
}

fn written(list: &DisplayList, tiled_fills: &[TiledFill], dpi: f32) -> Written {
    written_as(list, tiled_fills, dpi, true)
}

/// [`written`], with a path's tiled brush asked for (`asked`, ADR 5062) or left to its default.
fn written_as(list: &DisplayList, tiled_fills: &[TiledFill], dpi: f32, asked: bool) -> Written {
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
            tiled_paths_as_brushes: asked,
            ..xps::Options::default()
        },
    )
    .expect("the job writes")
}

/// How many tiled brushes the one page of `package` states: `TileMode="Tile"` is written on a
/// tiled brush alone, so a page written with its tiles states none.
fn brushes(package: &[u8]) -> usize {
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
    markup.matches("TileMode=\"Tile\"").count()
}

/// The path written as one brush and read back within the placed bound, no mark lost.
fn one_brush_within_the_bound(list: &DisplayList, fills: &[TiledFill], dpi: f32) {
    let written = written(list, fills, dpi);
    assert!(written.fallbacks.is_empty(), "{:?}", written.fallbacks);
    assert!(written.glyphs.as_paths.is_empty(), "{:?}", written.glyphs);
    assert_eq!(brushes(&written.package), 1, "one brush for the path");
    let read = xps::read(&written.package, &Limits::default()).expect("the package reads");
    let compared = check::read_back(list, &read[0], target(list, dpi)).expect("both draw");
    assert!(compared.within_placed_bound(), "{compared:?}");
    assert!(compared.keeps_every_placed_mark(), "{compared:?}");
    assert!(compared.inked > 0, "the fixture drew something");
}

/// A ring under the even-odd rule: the brush fills the path's own region, the hole left as the
/// rule leaves it (§8.5.3.3.3), which the read-back would show as a whole hole's pixels otherwise.
#[test]
fn an_even_odd_ring_filled_with_a_tiling_is_one_tiled_brush() {
    let (list, fills) = tiled_path(
        &pattern(),
        &ring(),
        Transform::new(1.5, 0.0, 0.0, 1.5, 30.0, 10.0),
        FillRule::EvenOdd,
    );
    one_brush_within_the_bound(&list, &fills, 150.0);
}

/// ADR 5062: unasked, the ring keeps the oracle's tiles, which read back within check 3's level
/// since every tile is the oracle's own drawing.
#[test]
fn a_tiled_path_keeps_its_tiles_unless_its_brush_is_asked_for() {
    let (list, fills) = tiled_path(
        &pattern(),
        &ring(),
        Transform::new(1.5, 0.0, 0.0, 1.5, 30.0, 10.0),
        FillRule::EvenOdd,
    );
    let written = written_as(&list, &fills, 150.0, false);
    assert!(written.fallbacks.is_empty(), "{:?}", written.fallbacks);
    assert_eq!(brushes(&written.package), 0, "the tiles, not a brush");
    let read = xps::read(&written.package, &Limits::default()).expect("the package reads");
    let compared = check::read_back(&list, &read[0], target(&list, 150.0)).expect("both draw");
    assert!(compared.within_placed_bound(), "{compared:?}");
    assert!(compared.inked > 0, "the fixture drew something");
}

/// The same ring under the non-zero rule, whose inner square winds the same way and so is filled.
#[test]
fn a_non_zero_ring_filled_with_a_tiling_is_one_tiled_brush() {
    let (list, fills) = tiled_path(
        &pattern(),
        &ring(),
        Transform::new(1.5, 0.0, 0.0, 1.5, 30.0, 10.0),
        FillRule::NonZero,
    );
    one_brush_within_the_bound(&list, &fills, 150.0);
}

/// A tile under ADR 4982's two device pixels keeps its tiles; a path carries no text, so nothing
/// is said of it as a glyph.
#[test]
fn a_tiled_path_under_the_bound_keeps_its_tiles() {
    let mut small = pattern();
    small.matrix = Transform::new(0.1, 0.0, 0.0, 0.1, 0.0, 0.0);
    let (list, fills) = tiled_path(
        &small,
        &ring(),
        Transform::new(1.0, 0.0, 0.0, 1.0, 30.0, 10.0),
        FillRule::EvenOdd,
    );
    let written = written(&list, &fills, 72.0);
    assert_eq!(brushes(&written.package), 0, "the tiles stay");
    assert!(written.glyphs.as_paths.is_empty(), "{:?}", written.glyphs);
    let read = xps::read(&written.package, &Limits::default()).expect("the package reads");
    let compared = check::read_back(&list, &read[0], target(&list, 72.0)).expect("both draw");
    assert!(compared.within_bound(), "{compared:?}");
}

/// A record the list no longer holds — a command outside the region's clip inside its range, as a
/// wrapper the interpreter added later would put there — keeps the tiles (ADR 4981 point 2).
#[test]
fn a_record_the_list_does_not_hold_keeps_the_tiles() {
    let (mut list, mut fills) = tiled_path(
        &pattern(),
        &ring(),
        Transform::new(1.5, 0.0, 0.0, 1.5, 30.0, 10.0),
        FillRule::EvenOdd,
    );
    list.push(Command::Fill {
        path: Arc::new(rectangle(150.0, 10.0, 190.0, 50.0)),
        transform: Transform::IDENTITY,
        fill_rule: FillRule::NonZero,
        paint: Paint::Solid(BLUE),
        clip: None,
        mask: None,
        blend: BlendMode::Normal,
    });
    let mut tiling = fills[0].tiling.as_ref().clone();
    tiling.commands = 0..list.command_count();
    fills[0].tiling = Arc::new(tiling);
    let written = written(&list, &fills, 150.0);
    assert_eq!(brushes(&written.package), 0, "the tiles stay");
    let read = xps::read(&written.package, &Limits::default()).expect("the package reads");
    let compared = check::read_back(&list, &read[0], target(&list, 150.0)).expect("both draw");
    assert!(compared.within_bound(), "{compared:?}");
}
