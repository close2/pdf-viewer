//! Check 3's read-back half over a document: every page printed under the print intent, written
//! as one XPS package, read back, and compared with the oracle (ADR 4428 point 1; RFC 0017 §6's
//! phase 2 measures section 2.2's samples with it).
//!
//! ```text
//! cargo run --release -p viewer-core --example print_xps_read_back -- <file.pdf> [dpi]
//! ```
//!
//! Prints one line a page — its fallbacks' area and constructs, the read-back's largest channel
//! difference and the oracle's inked pixels it lost — then the package's size in bytes and the
//! fallback area as a share of the document's pixels. The resolution defaults to 300 dpi, the
//! column RFC 0017 §2.3 prices the raster routes at.
#![expect(
    clippy::expect_used,
    clippy::print_stdout,
    clippy::cast_precision_loss,
    reason = "an instrument: a page that does not print or draw stops it loudly, its output is \
              its point, and its shares are figures for a reader"
)]

use pdf_render::Rasterizer as _;
use render_cpu::CpuRasterizer;
use viewer_core::{
    Answer, Command, DocumentId, Event, PrintPage, Printing, Query, Rendered, Sheet, Viewer,
};

fn main() {
    let mut arguments = std::env::args().skip(1);
    let path = arguments
        .next()
        .expect("usage: print_xps_read_back <file.pdf> [dpi]");
    let dpi: f32 = arguments.next().map_or(300.0, |dpi| {
        dpi.parse().expect("a resolution in dots per inch")
    });
    let bytes = std::fs::read(&path).expect("the file reads");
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
            scale: dpi / 72.0,
            page_scale: 1.0,
        })))
        .collect();
    settle(&mut viewer, events);
    let mut pages: Vec<Box<PrintPage>> = Vec::new();
    while let Answer::PrintPage(page) = viewer.query(Query::PrintPage(pages.len())) {
        pages.push(page);
    }
    let to_write: Vec<print_job::xps::PageToWrite<'_>> = pages
        .iter()
        .map(|page| print_job::xps::PageToWrite {
            list: &page.list,
            target: page.target.expect("the page fits the job's resolution"),
        })
        .collect();
    let written = print_job::xps::write(&to_write, &print_job::ticket::Ticket::default())
        .expect("the job writes");
    let read = print_job::xps::read(&written.package, &print_job::xps::Limits::default())
        .expect("the package reads back");
    let mut all_pixels = 0_u64;
    let mut fallback_pixels = 0_u64;
    for (index, (page, back)) in to_write.iter().zip(&read).enumerate() {
        let compared =
            print_job::check::read_back(page.list, back, page.target).expect("both pages draw");
        let fallbacks: Vec<_> = written
            .fallbacks
            .iter()
            .filter(|fallback| fallback.page == index)
            .collect();
        let area = fallbacks
            .iter()
            .fold(0_u64, |sum, fallback| sum.saturating_add(fallback.pixels));
        all_pixels = all_pixels.saturating_add(compared.pixels);
        fallback_pixels = fallback_pixels.saturating_add(area);
        let constructs: Vec<String> = fallbacks
            .iter()
            .map(|fallback| {
                let size = if fallback.whole_page {
                    "page"
                } else {
                    "region"
                };
                format!("{size}: {}", fallback.construct.row())
            })
            .collect();
        let fields = pages[index].fields.len();
        println!(
            "page {}: fallback {area} px of {} ({:.1} %) {constructs:?}; read-back max {} \
             differing {} inked {} lost {}; fields checked {fields}",
            index.saturating_add(1),
            compared.pixels,
            100.0 * area as f64 / compared.pixels.max(1) as f64,
            compared.max_difference,
            compared.differing,
            compared.inked,
            compared.inked_lost,
        );
    }
    println!(
        "package {} bytes; fallback {:.2} % of {} px; {} pages",
        written.package.len(),
        100.0 * fallback_pixels as f64 / all_pixels.max(1) as f64,
        all_pixels,
        read.len()
    );
}

/// Answers whatever renders the events asked for, so that the viewer holds a frame.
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
