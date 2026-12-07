//! Check 3's Windows half for a sheet of several pages (ADRs 4869 and 4950): a document and the
//! PDF that "Microsoft Print to PDF" made of `quorra-print`'s n-up job, compared cell by cell.
//!
//! ```text
//! cargo run -p print-windows --example printed_sheet -- <original.pdf> <printed.pdf> PAPER N-UP SCALE
//! ```
//!
//! `PAPER`, `N-UP` and `SCALE` are the job's own `--paper`, `--n-up` and `--scale` words. The first
//! sheet's pages are each drawn by the oracle as the job drew them — against the cell
//! `print_job::sheet` states for the page on that paper (ADR 4902), at the scale it states — and
//! laid at their cells on white paper (`print_job::check::sheet::oracle_sheet`); the printed
//! PDF's first page is drawn as the original's are, at 72 dpi, and each cell's rectangle of it is
//! compared with the oracle's (`cells_compared`).
//!
//! Prints each figure, and exits 1 naming each failure: a sheet count other than the pages' over
//! the pages a sheet, a printed sheet more than a point from the paper, a page drawn at a size
//! other than its cell's, or a cell whose structural similarity is below
//! `print_job::check::sheet::SIMILAR` or that inks under `INK_KEPT` of the pixels the oracle inks
//! there.
#![expect(
    clippy::expect_used,
    clippy::panic,
    clippy::print_stdout,
    reason = "a CI step: a document that does not open stops it loudly, and its figures are its \
              output"
)]

use pdf_render::Rasterizer as _;
use print_job::check::sheet::{
    CellReading, INK_KEPT, Placed, SIMILAR, cells_compared, oracle_sheet,
};
use print_job::sheet::{cell, placement};
use print_windows::job::{PagesPerSheet, Scaling, pages_per_sheet, paper_named, scaling_named};
use render_cpu::CpuRasterizer;
use viewer_core::{
    Answer, Command, DocumentId, Event, PrintPage, Printing, Query, Rendered, Sheet, Viewer,
};

/// Pixels a point: 72 dpi, the resolution check 3's Windows half compares a printed page at.
const PIXELS_PER_POINT: f32 = 1.0;

/// A document open and its print job started at [`PIXELS_PER_POINT`], with its page count.
fn started(path: &str) -> (Viewer, usize) {
    let bytes = std::fs::read(path).expect("the file reads");
    let mut viewer = Viewer::new(800, 800, 1.0);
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
            media: None,
            scale: PIXELS_PER_POINT,
            page_scale: 1.0,
        })))
        .collect();
    let pages = events
        .iter()
        .find_map(|event| match event {
            Event::Printing { pages, .. } => Some(*pages),
            _ => None,
        })
        .expect("the print job starts");
    settle(&mut viewer, events);
    (viewer, pages)
}

fn page(viewer: &mut Viewer, index: usize, path: &str) -> Box<PrintPage> {
    match viewer.query(Query::PrintPage(index)) {
        Answer::PrintPage(page) => page,
        _ => panic!("{path}: page {} does not print", index.saturating_add(1)),
    }
}

fn drawn(page: &PrintPage) -> pdf_render::Raster {
    let target = page.target.expect("a printed page has a target");
    CpuRasterizer::new()
        .rasterize(&page.list, target)
        .expect("the CPU backend draws the page")
}

fn main() {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let [original_path, printed_path, paper, n_up, scale] = arguments.as_slice() else {
        panic!("usage: printed_sheet <original.pdf> <printed.pdf> PAPER N-UP SCALE");
    };
    let paper = paper_named(paper)
        .expect("PAPER is one of --paper's names")
        .points();
    let per_sheet = n_up
        .parse()
        .ok()
        .and_then(pages_per_sheet)
        .expect("N-UP is 1, 2 or 4");
    let scaling = scaling_named(scale).expect("SCALE is actual, shrink or fit");
    let mut failures = Vec::new();

    let (placed, pages) = placed_pages(original_path, paper, scaling, per_sheet, &mut failures);
    let on_sheet = placed.len();

    let (mut printed, sheets) = started(printed_path);
    let expected = pages.div_ceil(per_sheet.count());
    println!("sheets: {sheets} (expected {expected}: {pages} pages, {on_sheet} a sheet)");
    if sheets != expected {
        failures.push(format!("{sheets} sheets printed of {expected}"));
    }
    let sheet = drawn(&page(&mut printed, 0, printed_path));
    let want = (paper.0 * PIXELS_PER_POINT, paper.1 * PIXELS_PER_POINT);
    println!(
        "sheet at 72 dpi: {}x{}, paper {want:?}",
        sheet.width, sheet.height
    );
    let oracle = oracle_sheet(paper, PIXELS_PER_POINT, &placed);
    let cells: Vec<_> = placed.iter().map(|page| page.cell).collect();
    match cells_compared(&sheet, &oracle, &cells, paper.1, PIXELS_PER_POINT) {
        Ok(readings) => {
            for reading in &readings {
                println!(
                    "cell {}: pixels {:?}, structural similarity {:.4}, ink {} of the oracle's {} \
                     ({:.3})",
                    reading.index.saturating_add(1),
                    reading.pixels,
                    reading.similarity,
                    reading.kept,
                    reading.inked,
                    reading.ink_kept()
                );
            }
            failures.extend(readings.iter().filter(|reading| !reading.holds()).map(
                |reading: &CellReading| {
                    format!(
                        "cell {}: structural similarity {:.3} (band {SIMILAR}), ink kept {:.3} \
                         (band {INK_KEPT})",
                        reading.index.saturating_add(1),
                        reading.similarity,
                        reading.ink_kept()
                    )
                },
            ));
        }
        Err(error) => failures.push(format!("the sheet could not be compared: {error}")),
    }
    for failure in &failures {
        println!("FAILED: {failure}");
    }
    if !failures.is_empty() {
        std::process::exit(1);
    }
    println!("check 3's Windows half holds for every cell of the sheet");
}

/// The first sheet's pages, each drawn by the oracle as the job draws it — against its cell as the
/// target media, at its scale (ADR 4902) — with the cell it lands in; and the document's page
/// count. A page drawn at a size other than its cell's is a failure.
fn placed_pages(
    original_path: &str,
    paper: (f32, f32),
    scaling: Scaling,
    per_sheet: PagesPerSheet,
    failures: &mut Vec<String>,
) -> (Vec<Placed>, usize) {
    let (mut original, pages) = started(original_path);
    let on_sheet = pages.min(per_sheet.count());
    let mut placed = Vec::new();
    for index in 0..on_sheet {
        let Answer::PrintSize(size) = original.query(Query::PrintSize(index)) else {
            panic!("page {} has no size", index.saturating_add(1));
        };
        let page_size = (size.width, size.height);
        let arranged = placement(paper, page_size, scaling, per_sheet).expect("the page is placed");
        let landing =
            cell(paper, page_size, scaling, per_sheet, index).expect("the page has a cell");
        // As the job draws it (ADR 4902): against its cell as the target media, at its scale.
        let events: Vec<Event> = original
            .handle(Command::Print(Printing::Paper(Sheet {
                media: Some(arranged.media_in_page_space()),
                scale: PIXELS_PER_POINT * arranged.page_scale,
                page_scale: arranged.page_scale,
            })))
            .collect();
        settle(&mut original, events);
        let raster = drawn(&page(&mut original, index, original_path));
        println!(
            "page {}: {:?} points, scale {:.4}, cell at {:?} of {:?}, drawn {}x{}",
            index.saturating_add(1),
            page_size,
            arranged.page_scale,
            landing.origin,
            landing.extent,
            raster.width,
            raster.height
        );
        let want = (
            landing.extent.0 * PIXELS_PER_POINT,
            landing.extent.1 * PIXELS_PER_POINT,
        );
        if (f64::from(raster.width) - f64::from(want.0)).abs() > 1.0
            || (f64::from(raster.height) - f64::from(want.1)).abs() > 1.0
        {
            failures.push(format!(
                "page {} was drawn {}x{}, not its cell's {want:?}",
                index.saturating_add(1),
                raster.width,
                raster.height
            ));
        }
        placed.push(Placed {
            raster,
            cell: landing,
        });
    }

    (placed, pages)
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
