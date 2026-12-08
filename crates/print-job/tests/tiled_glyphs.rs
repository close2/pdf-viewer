//! Glyphs filled with a tiling pattern (ISO 32000-2 §8.7.3) written as their outlines filled with a
//! tiled `VisualBrush` of the cell (ECMA-388 sections 13.3 and 13.4) beside a run that carries the
//! text (ADRs 4837, 4981 and 4982), and a tile under section 18.7.1's bound kept as its tiles.
//!
//! Each list is what the interpretation draws: per glyph, a clip of the glyph's outline, and every
//! lattice site the outline reaches is the cell's marks under `translate(i·XStep, j·YStep)` then
//! the pattern matrix, each site clipped to `/BBox` (§8.7.3.1: "These boundaries shall be used to
//! clip the pattern cell"); the side table's [`pdf_render::TilingMark`] names the first site's
//! commands as the cell. Expected values follow from those clauses: every glyph is in a run, the
//! run reads back as the line's text, and the page reads back within `check::PLACED_BOUND`, ADR
//! 4448's level and the one a tile's placement may add by ADR 4983's arithmetic.
#![expect(
    clippy::expect_used,
    reason = "test code: a fixture that does not write must fail loudly"
)]
#![expect(
    clippy::arithmetic_side_effects,
    clippy::cast_possible_truncation,
    clippy::cast_precision_loss,
    clippy::indexing_slicing,
    clippy::similar_names,
    reason = "test fixtures: small lattice indices and offsets inside a package this test wrote"
)]

use std::sync::Arc;

use pdf_render::display_list::Clip;
use pdf_render::paint::{BlendMode, Color, Paint};
use pdf_render::{
    Command, DisplayList, FillRule, GlyphMark, Path, PathCommand, Point, Rect, Size, TargetSpec,
    TilingMark, Transform,
};
use print_job::check;
use print_job::ticket::Ticket;
use print_job::xps::{self, GlyphAsPath, Limits, PageToWrite, Written};

fn rectangle(x0: f32, y0: f32, x1: f32, y1: f32) -> Path {
    let mut path = Path::new();
    path.push(PathCommand::MoveTo(Point::new(x0, y0)));
    path.push(PathCommand::LineTo(Point::new(x1, y0)));
    path.push(PathCommand::LineTo(Point::new(x1, y1)));
    path.push(PathCommand::LineTo(Point::new(x0, y1)));
    path.push(PathCommand::Close);
    path
}

/// A tiling pattern as the interpretation places it: the matrix and steps `lattice` chose, the
/// box, and the cell's marks in pattern space.
struct Pattern {
    matrix: Transform,
    step: (f32, f32),
    bbox: [f32; 4],
    marks: Vec<(Path, Color)>,
}

/// A glyph outline with a counter, so that its interior is not one rectangle: the counter runs the
/// other way round, a hole under the non-zero rule.
fn outline() -> Arc<Path> {
    let mut glyph = rectangle(0.05, 0.0, 0.6, 0.7);
    for command in rectangle(0.2, 0.55, 0.45, 0.15).commands() {
        glyph.push(*command);
    }
    Arc::new(glyph)
}

/// A line of `text`, one glyph a letter at `size` from `x` along `y`, each filled with `pattern`.
fn tiled_line(
    pattern: &Pattern,
    text: &str,
    (x, y, size): (f32, f32, f32),
) -> (DisplayList, Vec<GlyphMark>) {
    let mut list = DisplayList::new(Size::new(200.0, 100.0));
    list.set_content_clip(Rect::from_corners(
        Point::new(0.0, 0.0),
        Point::new(200.0, 100.0),
    ));
    let outline = outline();
    let into_pattern = pattern.matrix.invert().expect("the matrix is invertible");
    let mut glyphs = Vec::new();
    let mut at = x;
    for (code, letter) in (0_u32..).zip(text.chars()) {
        let transform = Transform::new(size, 0.0, 0.0, size, at, y);
        at += 0.66 * size;
        let start = list.command_count();
        let region = list
            .add_clip(Clip {
                path: outline.as_ref().clone(),
                transform,
                fill_rule: FillRule::NonZero,
                parent: None,
            })
            .expect("a clip");
        let reach = outline
            .hull()
            .expect("an outline")
            .mapped(transform)
            .mapped(into_pattern);
        let [b0, c0, b1, c1] = pattern.bbox;
        // A negative step names the lattice its magnitude does (§8.7.3.1's sites are the same set),
        // so the sites are placed by the magnitudes and the mark states the step as given.
        let (sx, sy) = (pattern.step.0.abs(), pattern.step.1.abs());
        let columns =
            ((reach.min.x - b1) / sx).floor() as i32..=((reach.max.x - b0) / sx).ceil() as i32;
        let rows =
            ((reach.min.y - c1) / sy).floor() as i32..=((reach.max.y - c0) / sy).ceil() as i32;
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
        let cell: Arc<[Command]> = list.commands()[start..cell_end].into();
        glyphs.push(GlyphMark {
            outline: Arc::clone(&outline),
            transform,
            font: 7,
            code,
            advance: 0.66,
            text: letter.to_string(),
            tiling: Some(Arc::new(TilingMark {
                commands: start..list.command_count(),
                region_clip: Some(region),
                cell,
                matrix: pattern.matrix,
                step: pattern.step,
                site: (first.0 as f32 * sx, first.1 as f32 * sy),
                bbox: Some(pattern.bbox),
            })),
            stroke: None,
            filled: true,
        });
    }
    (list, glyphs)
}

fn target(list: &DisplayList, dpi: f32) -> TargetSpec {
    TargetSpec::for_page(list, dpi / 72.0, 1 << 26).expect("a small page has a target")
}

fn written(list: &DisplayList, glyphs: &[GlyphMark], dpi: f32) -> Written {
    written_with(list, glyphs, dpi, xps::Options::default())
}

fn written_with(
    list: &DisplayList,
    glyphs: &[GlyphMark],
    dpi: f32,
    options: xps::Options,
) -> Written {
    xps::write(
        &[PageToWrite {
            list,
            target: target(list, dpi),
            glyphs,
            tiled_fills: &[],
            images: &[],
            colours: &[],
        }],
        &Ticket::default(),
        &options,
    )
    .expect("the job writes")
}

/// The page markup of a one-page package, inflated.
fn page_markup(package: &[u8]) -> String {
    use std::io::Read as _;
    let mut out = String::new();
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
                    .read_to_string(&mut out)
                    .expect("the page inflates");
            } else {
                out.push_str(&String::from_utf8_lossy(body));
            }
        }
        at += 30 + name_length + compressed;
    }
    out
}

/// The line written and read back: every glyph in a run, the line's text read back from the
/// package, the page within one level of the oracle and no mark lost; and the brushes written.
fn keeps_its_text(pattern: &Pattern, dpi: f32) -> String {
    let text = "Tiled";
    let (list, glyphs) = tiled_line(pattern, text, (20.0, 30.0, 40.0));
    let written = written(&list, &glyphs, dpi);
    assert!(written.fallbacks.is_empty(), "{:?}", written.fallbacks);
    assert_eq!(written.glyphs.in_runs, text.len(), "{:?}", written.glyphs);
    assert!(written.glyphs.as_paths.is_empty(), "{:?}", written.glyphs);
    let pages =
        xps::read_pages(&written.package, &Limits::default()).expect("the package reads back");
    let read_text: String = pages[0]
        .glyphs
        .iter()
        .map(|glyph| glyph.text.as_str())
        .collect();
    assert_eq!(read_text, text, "the run carries the line's text");
    let read = xps::read(&written.package, &Limits::default()).expect("the package reads");
    let compared = check::read_back(&list, &read[0], target(&list, dpi)).expect("both draw");
    assert!(compared.within_placed_bound(), "{compared:?}");
    assert!(compared.keeps_every_placed_mark(), "{compared:?}");
    assert!(compared.inked > 0, "the fixture drew something");
    let markup = page_markup(&written.package);
    assert_eq!(
        markup.matches("TileMode=\"Tile\"").count(),
        text.len(),
        "one brush a glyph"
    );
    markup
}

/// A dot of radius `r` at `(x, y)` in pattern space, as a square: what a cell's mark is does not
/// matter to the lattice, only where it lies.
fn dot(x: f32, y: f32, r: f32) -> Path {
    rectangle(x - r, y - r, x + r, y + r)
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

/// A coloured cell whose box is its step: two marks inside the box, at a rotated and scaled
/// pattern matrix (§8.7.2: pattern space to the page's default space whatever the text matrix).
#[test]
fn a_coloured_cell_one_step_across_is_a_tiled_brush_and_the_line_keeps_its_text() {
    let pattern = Pattern {
        matrix: Transform::new(0.8, 0.3, -0.3, 0.8, 3.0, 5.0),
        step: (6.0, 6.0),
        bbox: [0.0, 0.0, 6.0, 6.0],
        marks: vec![(dot(1.5, 1.5, 1.0), RED), (dot(4.0, 4.2, 1.2), BLUE)],
    };
    let markup = keeps_its_text(&pattern, 150.0);
    assert!(
        markup.contains("Viewbox=\"0,0,6,6\""),
        "the viewbox is the cell"
    );
}

/// A step larger than the box: the tile beyond the box is transparent (section 13.4), so the page
/// shows the gaps §8.7.3.1's lattice leaves.
#[test]
fn a_step_larger_than_the_box_leaves_its_gaps() {
    let pattern = Pattern {
        matrix: Transform::new(1.0, 0.0, 0.0, 1.0, 0.0, 0.0),
        step: (9.0, 7.0),
        bbox: [0.0, 0.0, 5.0, 5.0],
        marks: vec![(dot(2.5, 2.5, 1.5), RED)],
    };
    keeps_its_text(&pattern, 150.0);
}

/// A step smaller than the box, so neighbouring cells overlap: the cell's second mark, past the
/// first step, reaches the tile only through the neighbour copy the visual draws (ADR 4837 point
/// 2), and a negative `/XStep` names the same lattice as its magnitude.
#[test]
fn a_step_smaller_than_the_box_draws_the_neighbour_copies_inside_the_visual() {
    let pattern = Pattern {
        matrix: Transform::new(1.2, 0.0, 0.0, 1.2, 1.0, 2.0),
        step: (-5.0, 5.0),
        bbox: [0.0, 0.0, 10.0, 5.0],
        marks: vec![(dot(1.5, 2.5, 0.8), RED), (dot(8.0, 2.5, 0.8), BLUE)],
    };
    let markup = keeps_its_text(&pattern, 150.0);
    assert_eq!(
        markup.matches("<Canvas RenderTransform=").count(),
        2 * "Tiled".len() + 1,
        "two copies of the cell reach each tile, beside the page's root canvas"
    );
}

/// Table 74's code 2: the lattice placed as the file states it, steps a fraction of a device pixel
/// off whole ones. Section 18.7.3's running placement delta is the consumer's; the read-back places
/// each tile precisely, as the clause requires.
#[test]
fn a_tiling_of_code_two_at_fractional_device_steps_keeps_its_text() {
    let pattern = Pattern {
        matrix: Transform::new(1.0, 0.0, 0.0, 1.0, 0.37, 0.61),
        step: (3.73, 4.19),
        bbox: [0.0, 0.0, 3.73, 4.19],
        marks: vec![(dot(1.8, 2.1, 0.9), BLUE)],
    };
    keeps_its_text(&pattern, 150.0);
}

/// A tile narrower than [`SMALLEST_TILE`]'s two device pixels keeps its tiles, says so in the
/// report, and the page is still the oracle's drawing.
#[test]
fn a_tile_under_the_bound_keeps_its_tiles_and_says_so() {
    // At 72 dpi a pattern unit is one device pixel; a step of 1.5 is under two.
    let pattern = Pattern {
        matrix: Transform::IDENTITY,
        step: (1.5, 1.5),
        bbox: [0.0, 0.0, 1.5, 1.5],
        marks: vec![(dot(0.75, 0.75, 0.4), RED)],
    };
    let (list, glyphs) = tiled_line(&pattern, "ab", (20.0, 30.0, 20.0));
    let written = written(&list, &glyphs, 72.0);
    assert_eq!(written.glyphs.in_runs, 0, "{:?}", written.glyphs);
    assert_eq!(
        written.glyphs.as_paths,
        vec![(0, GlyphAsPath::TileUnderTheBound, 2)]
    );
    assert!(!page_markup(&written.package).contains("TileMode=\"Tile\""));
    let read = xps::read(&written.package, &Limits::default()).expect("the package reads");
    let compared = check::read_back(&list, &read[0], target(&list, 72.0)).expect("both draw");
    assert!(compared.within_bound(), "{compared:?}");
}

/// ADR 5030's probe: under [`xps::Options::tiled_brush_in_runs`] each tiled glyph is a run of its
/// own whose `Glyphs.Fill` is the tiling's brush (ECMA-388 sections 12.1 and 13.4), with no `<Path>`
/// filled by the brush and no trace run; the runs read back as the line's text, and the reader,
/// filling each glyph's outline with the brush, draws the page within `check::PLACED_BOUND`.
#[test]
fn the_probe_writes_each_tiled_glyph_as_a_run_filled_with_its_brush() {
    let pattern = Pattern {
        matrix: Transform::new(0.8, 0.3, -0.3, 0.8, 3.0, 5.0),
        step: (6.0, 6.0),
        bbox: [0.0, 0.0, 6.0, 6.0],
        marks: vec![(dot(1.5, 1.5, 1.0), RED), (dot(4.0, 4.2, 1.2), BLUE)],
    };
    let text = "Tiled";
    let (list, glyphs) = tiled_line(&pattern, text, (20.0, 30.0, 40.0));
    let options = xps::Options {
        tiled_brush_in_runs: true,
        tiled_paths_as_brushes: false,
        ..xps::Options::default()
    };
    let written = written_with(&list, &glyphs, 150.0, options);
    assert!(written.fallbacks.is_empty(), "{:?}", written.fallbacks);
    assert_eq!(written.glyphs.in_runs, text.len(), "{:?}", written.glyphs);
    let markup = page_markup(&written.package);
    assert_eq!(
        markup.matches("<Glyphs.Fill><VisualBrush").count(),
        text.len(),
        "one run a glyph, filled with its brush"
    );
    assert!(
        !markup.contains("<Path.Fill><VisualBrush"),
        "no path paints it"
    );
    assert!(!markup.contains("Opacity=\"0.001953125\""), "no trace run");
    let pages =
        xps::read_pages(&written.package, &Limits::default()).expect("the package reads back");
    let read_text: String = pages[0]
        .glyphs
        .iter()
        .map(|glyph| glyph.text.as_str())
        .collect();
    assert_eq!(read_text, text, "the runs carry the line's text");
    let read = xps::read(&written.package, &Limits::default()).expect("the package reads");
    let compared = check::read_back(&list, &read[0], target(&list, 150.0)).expect("both draw");
    assert!(compared.within_placed_bound(), "{compared:?}");
    assert!(compared.keeps_every_placed_mark(), "{compared:?}");
}
