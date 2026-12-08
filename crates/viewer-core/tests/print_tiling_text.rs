//! Text filled with a tiling pattern (ISO 32000-2 §8.7.3) over a whole print: the page interpreted
//! for paper records what each glyph's tiling expanded (`pdf_render::TilingMark`, ADR 4981), and the
//! print job writes each glyph as its outline under the pattern's tiled `VisualBrush` beside a run
//! of its text, so that the printed page keeps its text (the owner's word in ADR 4837).
//!
//! Expected values follow from the clauses: §9.3.6's mode 0 fills each glyph with the current colour,
//! here a pattern; §8.7.3.1 replicates the cell "at fixed horizontal and vertical intervals" and
//! clips it to `/BBox`; Table 74's `PaintType` 2 pours the `scn` colour through the cell. The text
//! is the shown string (§9.10.2 over Helvetica's standard encoding), and the page reads back within
//! `print_job::check::PLACED_BOUND` of the oracle (ADR 4983).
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

const LINE: &str = "Tiled";

/// One page showing [`LINE`] at 48 points in the pattern `/P`, whose dictionary entries and cell are
/// `pattern` and `cell`, selected by `select` (`/Pattern cs /P scn`, or with a colour for an
/// uncoloured pattern).
fn document(pattern: &str, cell: &str, select: &str) -> Vec<u8> {
    document_of(
        &format!("{select} BT /F1 48 Tf 40 120 Td ({LINE}) Tj ET"),
        pattern,
        cell,
    )
}

/// One page whose content is `content`, with the pattern `/P` of `pattern`'s entries and `cell`.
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
           /Resources << /Font << /F1 6 0 R >> /Pattern << /P 5 0 R >> \
           /ColorSpace << /U [/Pattern /DeviceRGB] >> >> /Contents 4 0 R >>"
            .to_vec(),
        stream("", &content),
        stream(
            &format!("/Type /Pattern /PatternType 1 {pattern}"),
            cell.as_bytes(),
        ),
        b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>".to_vec(),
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
            scale: 300.0 / 72.0,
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

/// The page printed: every glyph marked with its tiling, every glyph in a run, the line read back
/// as text, and the page within one level of the oracle.
fn keeps_its_text(bytes: Vec<u8>) {
    let page = printed(bytes);
    let marked = page
        .glyphs
        .iter()
        .filter(|glyph| glyph.tiling.is_some())
        .count();
    assert_eq!(marked, LINE.len(), "each glyph records its tiling");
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
        &Options::default(),
    )
    .expect("the page writes");
    assert!(written.fallbacks.is_empty(), "{:?}", written.fallbacks);
    assert_eq!(written.glyphs.in_runs, LINE.len(), "{:?}", written.glyphs);
    assert!(written.glyphs.as_paths.is_empty(), "{:?}", written.glyphs);
    let pages = print_job::xps::read_pages(&written.package, &Limits::default())
        .expect("the package reads back");
    let text: String = pages[0]
        .glyphs
        .iter()
        .map(|glyph| glyph.text.as_str())
        .collect();
    assert_eq!(text, LINE, "the printed page keeps the line's text");
    let read =
        print_job::xps::read(&written.package, &Limits::default()).expect("the package reads");
    let compared =
        print_job::check::read_back(&page.list, &read[0], target).expect("both pages draw");
    assert!(compared.within_placed_bound(), "{compared:?}");
    assert!(compared.keeps_every_placed_mark(), "{compared:?}");
}

/// A coloured cell (Table 74's `PaintType` 1) of constant spacing (`TilingType` 1, snapped to the
/// job's pixels), its box its step.
#[test]
fn text_in_a_coloured_tiling_prints_as_text_under_its_brush() {
    keeps_its_text(document(
        "/PaintType 1 /TilingType 1 /BBox [0 0 6 6] /XStep 6 /YStep 6 \
         /Matrix [1 0.25 -0.25 1 3 2] /Resources << >>",
        "0.8 0.1 0.1 rg 1 1 2 2 re f 0.1 0.2 0.7 rg 3.5 3.2 1.6 1.8 re f",
        "/Pattern cs /P scn",
    ));
}

/// An uncoloured cell (`PaintType` 2) of `TilingType` 2, the colour given at `scn` (§8.7.3.3), with
/// a step smaller than its box so that cells overlap.
#[test]
fn text_in_an_uncoloured_overlapping_tiling_prints_as_text_under_its_brush() {
    keeps_its_text(document(
        "/PaintType 2 /TilingType 2 /BBox [0 0 10 5] /XStep 5 /YStep 5 \
         /Matrix [1.1 0 0 1.1 0.3 0.7] /Resources << >>",
        "1 1.5 1.5 1.5 re f 7.4 2 1.4 1.5 re f",
        "/U cs 0.1 0.5 0.3 /P scn",
    ));
}

/// A step larger than the box, in `TilingType` 3: the gaps stay unpainted.
#[test]
fn text_in_a_tiling_with_gaps_prints_as_text_under_its_brush() {
    keeps_its_text(document(
        "/PaintType 1 /TilingType 3 /BBox [0 0 4 4] /XStep 7 /YStep 6 /Resources << >>",
        "0.2 0.3 0.8 rg 1 1 2 2 re f",
        "/Pattern cs /P scn",
    ));
}

/// A ring filled with `f*` in a coloured tiling (ADR 5031): the page interpreted for paper records
/// the path's tiling, the job asked for it writes it as the path filled with the tiling's brush — a package other
/// than the one its tiles make — and both read back within the bounds of what each placed.
#[test]
fn a_path_filled_with_a_tiling_prints_as_the_path_under_its_brush() {
    let page = printed(document_of(
        "/Pattern cs /P scn 40 40 200 100 re 100 70 60 40 re f*",
        "/PaintType 1 /TilingType 1 /BBox [0 0 6 6] /XStep 6 /YStep 6 \
         /Matrix [1 0.25 -0.25 1 3 2] /Resources << >>",
        "0.8 0.1 0.1 rg 1 1 2 2 re f 0.1 0.2 0.7 rg 3.5 3.2 1.6 1.8 re f",
    ));
    assert_eq!(page.tiled_fills.len(), 1, "the path records its tiling");
    let target = page.target.expect("the page fits the job's resolution");
    let write = |tiled_fills: &[pdf_render::TiledFill]| {
        print_job::xps::write(
            &[PageToWrite {
                list: &page.list,
                target,
                glyphs: &page.glyphs,
                tiled_fills,
                images: &page.images,
                colours: &[],
            }],
            &print_job::ticket::Ticket::default(),
            // ADR 5062: a path's brush is written where it is asked for.
            &Options {
                tiled_paths_as_brushes: true,
                ..Options::default()
            },
        )
        .expect("the page writes")
    };
    let brushed = write(&page.tiled_fills);
    let tiles = write(&[]);
    assert!(brushed.fallbacks.is_empty(), "{:?}", brushed.fallbacks);
    assert_ne!(
        brushed.package, tiles.package,
        "the record is what is written"
    );
    assert!(
        brushed.package.len() < tiles.package.len(),
        "one cell a brush, where the tiles are every copy"
    );
    let read =
        print_job::xps::read(&brushed.package, &Limits::default()).expect("the package reads");
    let compared =
        print_job::check::read_back(&page.list, &read[0], target).expect("both pages draw");
    assert!(compared.within_placed_bound(), "{compared:?}");
    assert!(compared.keeps_every_placed_mark(), "{compared:?}");
    assert!(compared.inked > 0, "the ring drew");
}
