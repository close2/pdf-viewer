//! Review 2572's findings 1 to 3 printed (ADR 4810): `rendering-rules.pdf` and the PDF "Microsoft
//! Print to PDF" made of `quorra-print`'s job, each drawn at 600 dpi by this tree, and each mark
//! `tests/support/rule_marks.rs` derives from ISO 32000-2 read on both.
//!
//! ```text
//! cargo run -p print-windows --example printed_rules -- <rendering-rules.pdf> <printed.pdf>
//! ```
//!
//! The original is read first: a mark the oracle's own drawing does not show is a fault in the
//! derivation or in the oracle, and says so apart from the print's. Exits 1 naming each mark
//! either drawing does not show.
#![expect(
    clippy::expect_used,
    clippy::panic,
    clippy::print_stdout,
    reason = "a CI step: a document that does not open stops it loudly, and its figures are its \
              output"
)]

#[path = "../tests/support/rule_marks.rs"]
mod rule_marks;

use pdf_render::Rasterizer as _;
use render_cpu::CpuRasterizer;
use viewer_core::{Answer, Command, DocumentId, Event, Printing, Query, Rendered, Sheet, Viewer};

/// The first page of the document at `path`, under the print intent, drawn at [`rule_marks::DPI`].
fn drawn(path: &str) -> pdf_render::Raster {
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
            scale: rule_marks::DPI / 72.0,
            page_scale: 1.0,
        })))
        .collect();
    settle(&mut viewer, events);
    let Answer::PrintPage(page) = viewer.query(Query::PrintPage(0)) else {
        panic!("{path}: the first page does not print");
    };
    let target = page
        .target
        .unwrap_or_else(|| panic!("{path}: the first page has no target"));
    CpuRasterizer::new()
        .rasterize(&page.list, target)
        .expect("the page draws")
}

fn main() {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let [original, printed] = arguments.as_slice() else {
        panic!("usage: printed_rules <rendering-rules.pdf> <printed.pdf>");
    };
    let mut failed = false;
    for (which, path) in [("original", original), ("printed", printed)] {
        let failures = rule_marks::failures(&drawn(path));
        for mark in rule_marks::MARKS {
            let failure = failures
                .iter()
                .find(|failure| failure.starts_with(mark.what));
            match failure {
                Some(failure) => println!("{which}: FAILED: {failure}"),
                None => println!("{which}: holds: {}", mark.what),
            }
        }
        failed |= !failures.is_empty();
    }
    if failed {
        std::process::exit(1);
    }
    println!("every mark the standard paints printed as it paints it");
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
