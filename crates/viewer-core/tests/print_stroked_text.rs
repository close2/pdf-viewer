//! Text only stroked (ISO 32000-2 §9.3.6's rendering modes 1 and 5) over a whole print: the page
//! interpreted for paper marks each stroked glyph with the path its stroke strokes
//! (`pdf_render::GlyphMark::stroke`), and the print job writes the stroke as it was beside a trace
//! run of the glyph's text (ADR 5061), so that the printed page keeps text drawn only as outlines.
//!
//! Expected values follow from the clauses: §9.3.6's Table 104 gives mode 1 "Stroke text" and mode 5
//! "Stroke text and add to path for clipping", neither filling; §8.7.2 makes a pattern a stroke's
//! colour as it is a fill's. The text is the shown string (§9.10.2 over Helvetica's standard
//! encoding), stated once whether the glyph's fill or its stroke carries it, and the page reads back
//! within `print_job::check::PLACED_BOUND` of the oracle (ADR 4983), a trace moving no eight-bit
//! pixel (ADR 4898).
#![expect(
    clippy::expect_used,
    clippy::panic,
    clippy::arithmetic_side_effects,
    reason = "test code: a fixture that cannot exercise the rule must fail loudly, and the \
              offsets below are the small integers this file wrote"
)]

use std::io::Write as _;

use pdf_render::Rasterizer as _;
use print_job::xps::{Limits, Options, PageToWrite};
use render_cpu::CpuRasterizer;
use viewer_core::{
    Answer, Command, DocumentId, Event, PrintPage, Printing, Query, Rendered, Sheet, Viewer,
};

const LINE: &str = "Outlined";

/// A six-point coloured cell of constant spacing, its box its step.
const TILING: &str =
    "/PaintType 1 /TilingType 1 /BBox [0 0 6 6] /XStep 6 /YStep 6 /Resources << >>";
const CELL: &str = "0.6 0.1 0.1 rg 0 0 6 6 re f 0.1 0.2 0.7 rg 2 2 2 2 re f";

/// [`LINE`] at 48 points under `before` (the colour and the mode), the text object closed by `ET`.
fn document(before: &str) -> Vec<u8> {
    document_of(
        &format!("{before} 1.5 w BT /F1 48 Tf 40 120 Td ({LINE}) Tj ET"),
        TILING,
        CELL,
    )
}

/// One page whose content is `content`, with the tiling `/P` of `pattern`'s entries and `cell`
/// and the axial shading pattern `/S`.
fn document_of(content: &str, pattern: &str, cell: &str) -> Vec<u8> {
    let content = content.as_bytes().to_vec();
    let stream = |dictionary: &str, data: &[u8]| {
        let mut out = format!("<< {dictionary} /Length {} >>\nstream\n", data.len()).into_bytes();
        out.extend_from_slice(data);
        out.extend_from_slice(b"\nendstream");
        out
    };
    let objects: Vec<Vec<u8>> = vec![
        b"<< /Type /Catalog /Pages 2 0 R >>".to_vec(),
        b"<< /Type /Pages /Kids [3 0 R] /Count 1 >>".to_vec(),
        b"<< /Type /Page /Parent 2 0 R /MediaBox [0 0 300 300] \
           /Resources << /Font << /F1 6 0 R >> /Pattern << /P 5 0 R /S 7 0 R >> >> \
           /Contents 4 0 R >>"
            .to_vec(),
        stream("", &content),
        stream(
            &format!("/Type /Pattern /PatternType 1 {pattern}"),
            cell.as_bytes(),
        ),
        b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>".to_vec(),
        b"<< /PatternType 2 /Shading << /ShadingType 2 /ColorSpace /DeviceRGB \
           /Coords [40 0 260 0] /Function << /FunctionType 2 /Domain [0 1] \
           /C0 [0.1 0.5 0.2] /C1 [0.2 0.4 0.8] /N 1 >> >> >>"
            .to_vec(),
    ];
    let mut out = b"%PDF-1.7\n".to_vec();
    let mut offsets = Vec::new();
    for (index, body) in objects.iter().enumerate() {
        offsets.push(out.len());
        let _ = writeln!(out, "{} 0 obj", index + 1);
        out.extend_from_slice(body);
        out.extend_from_slice(b"\nendobj\n");
    }
    let xref = out.len();
    let size = objects.len() + 1;
    let _ = write!(out, "xref\n0 {size}\n0000000000 65535 f \n");
    for offset in offsets {
        let _ = writeln!(out, "{offset:010} 00000 n ");
    }
    let _ = write!(
        out,
        "trailer\n<< /Size {size} /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF\n"
    );
    out
}

/// Page one of `bytes`, interpreted for paper at 300 dpi.
fn printed(bytes: Vec<u8>) -> Box<PrintPage> {
    printed_at(bytes, 300.0)
}

/// Page one of `bytes`, interpreted for paper at `dpi`.
fn printed_at(bytes: Vec<u8>, dpi: f32) -> Box<PrintPage> {
    let mut viewer = Viewer::new(400, 400, 1.0);
    let events: Vec<Event> = viewer
        .handle(Command::Open {
            id: DocumentId(1),
            bytes: bytes.into(),
            password: None,
            fragment: None,
        })
        .collect();
    settle(&mut viewer, events);
    let events: Vec<Event> = viewer
        .handle(Command::Print(Printing::Start(Sheet {
            media: Some([0.0, 0.0, 595.0, 842.0]),
            scale: dpi / 72.0,
            page_scale: 1.0,
        })))
        .collect();
    settle(&mut viewer, events);
    match viewer.query(Query::PrintPage(0)) {
        Answer::PrintPage(page) => page,
        _ => panic!("a job is running, so page one prints"),
    }
}

fn settle(viewer: &mut Viewer, events: Vec<Event>) {
    for event in events {
        let Event::NeedsRender(request) = event else {
            continue;
        };
        let raster = CpuRasterizer::new()
            .rasterize(&request.list, request.target)
            .expect("the CPU backend draws this page");
        let more: Vec<Event> = viewer
            .handle(Command::RenderReady {
                token: request.token,
                rendered: Rendered::Raster(raster),
            })
            .collect();
        settle(viewer, more);
    }
}

/// Page one of `bytes` printed with `options`: every glyph marked as stroked, every glyph in a run,
/// the line read back as text once, and the page within the placed bound of the oracle.
///
/// `regions` is how many fallback regions the page is written with: a stroke the format draws
/// no brush for is the oracle's drawing in one, and its text is stated after the page's marks.
fn keeps_its_text(bytes: Vec<u8>, options: Options, (filled, regions): (bool, usize)) {
    let page = printed(bytes);
    let stroked = page
        .glyphs
        .iter()
        .filter(|glyph| glyph.stroke.is_some() && glyph.filled == filled)
        .count();
    assert_eq!(stroked, LINE.len(), "each glyph is marked by its stroke");
    assert_eq!(
        page.unmarked_glyphs.total(),
        0,
        "{:?}",
        page.unmarked_glyphs
    );
    let target = page.target.expect("the page fits the job's resolution");
    let written = print_job::xps::write(
        &[PageToWrite {
            list: &page.list,
            target,
            glyphs: &page.glyphs,
            tiled_fills: &page.tiled_fills,
            images: &page.images,
            colours: &[],
        }],
        &print_job::ticket::Ticket::default(),
        &options,
    )
    .expect("the page writes");
    assert_eq!(written.fallbacks.len(), regions, "{:?}", written.fallbacks);
    assert_eq!(written.glyphs.in_runs, LINE.len(), "{:?}", written.glyphs);
    assert!(written.glyphs.as_paths.is_empty(), "{:?}", written.glyphs);
    let pages = print_job::xps::read_pages(&written.package, &Limits::default())
        .expect("the package reads back");
    let text: String = pages[0]
        .glyphs
        .iter()
        .map(|glyph| glyph.text.as_str())
        .collect();
    assert_eq!(text, LINE, "the printed page keeps the line's text, once");
    let read =
        print_job::xps::read(&written.package, &Limits::default()).expect("the package reads");
    let compared =
        print_job::check::read_back(&page.list, &read[0], target).expect("both pages draw");
    assert!(compared.within_placed_bound(), "{compared:?}");
    assert!(compared.keeps_every_placed_mark(), "{compared:?}");
    assert!(compared.inked > 0, "the line drew");
}

/// Mode 1 in a solid colour: each stroke a path, the text a trace beside it.
#[test]
fn text_stroked_in_a_solid_colour_prints_with_its_text() {
    keeps_its_text(
        document("0.1 0.2 0.7 RG 1 Tr"),
        Options::default(),
        (false, 0),
    );
}

/// Mode 5, which strokes and adds to the clip: the stroke is mode 1's, and the clip paints nothing.
#[test]
fn text_stroked_and_clipped_prints_with_its_text() {
    keeps_its_text(
        document("0.1 0.2 0.7 RG 5 Tr"),
        Options::default(),
        (false, 0),
    );
}

/// Mode 1 in an axial shading pattern (§8.7.4.5.3): the shaded strokes are a region the oracle
/// draws, and the text is stated after the page's marks inside the clip the strokes were drawn in.
#[test]
fn text_stroked_in_a_shading_pattern_prints_with_its_text() {
    keeps_its_text(
        document("/Pattern CS /S SCN 1 Tr"),
        Options::default(),
        (false, 1),
    );
}

/// Mode 1 in a tiling pattern: the stroke keeps the oracle's tiles (ADR 5062), and the text is
/// stated after the page's marks inside the clip the tiles were drawn in.
#[test]
fn text_stroked_in_a_tiling_prints_with_its_text() {
    keeps_its_text(
        document("/Pattern CS /P SCN 1 Tr"),
        Options::default(),
        (false, 0),
    );
}

/// The same, with a path's tiled brush asked for: the stroke is its path under the tiling's brush
/// (ADR 5045), and the text rides beside it.
#[test]
fn text_stroked_in_a_tiling_under_its_brush_prints_with_its_text() {
    keeps_its_text(
        document("/Pattern CS /P SCN 1 Tr"),
        Options {
            tiled_paths_as_brushes: true,
            ..Options::default()
        },
        (false, 0),
    );
}

/// Mode 2, filled and stroked: the fill's run states the text and the stroke states it no more.
#[test]
fn text_filled_and_stroked_prints_its_text_once() {
    keeps_its_text(
        document("0.8 0.8 0.2 rg 0.1 0.2 0.7 RG 2 Tr"),
        Options::default(),
        (true, 0),
    );
}

/// Mode 6, filled, stroked and added to the clip, its fill in a shading pattern: the fill's trace
/// run states the text and the stroke states it no more.
#[test]
fn text_filled_in_a_shading_and_stroked_prints_its_text_once() {
    keeps_its_text(
        document("/Pattern cs /S scn 0.1 0.2 0.7 RG 6 Tr"),
        Options::default(),
        (true, 0),
    );
}

/// ADR 5063: at 150 dpi the six-point cell is 12.5 device pixels, so its tiles' edges fall inside
/// pixels. A glyph filled with the tiling (an `F`, whose bounding box holds tiles its interior never
/// reaches) and one stroked with it (an `S` whose top lies on a row of the lattice) read back as the
/// interpretation drew them: the read-back draws the tiles the interpretation's scan keeps for the
/// fill, and the span it keeps for the stroke, one cell past the hull on each side, so no tile the
/// oracle drew is missing from an anti-aliased edge pixel or added to one.
#[test]
fn tiled_glyphs_at_a_fractional_device_step_read_back_within_the_placed_bound() {
    let page = printed_at(
        document_of(
            "/Pattern cs /P scn /Pattern CS /P SCN 1.5 w BT /F1 36 Tf 40 200 Td (F) Tj \
             1 Tr 0 -40 Td (S) Tj ET",
            TILING,
            CELL,
        ),
        150.0,
    );
    let target = page.target.expect("the page fits the job's resolution");
    let written = print_job::xps::write(
        &[PageToWrite {
            list: &page.list,
            target,
            glyphs: &page.glyphs,
            tiled_fills: &page.tiled_fills,
            images: &page.images,
            colours: &[],
        }],
        &print_job::ticket::Ticket::default(),
        &Options {
            tiled_paths_as_brushes: true,
            ..Options::default()
        },
    )
    .expect("the page writes");
    let read =
        print_job::xps::read(&written.package, &Limits::default()).expect("the package reads");
    let compared =
        print_job::check::read_back(&page.list, &read[0], target).expect("both pages draw");
    assert!(compared.within_placed_bound(), "{compared:?}");
    assert!(compared.keeps_every_placed_mark(), "{compared:?}");
}
