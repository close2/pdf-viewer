//! ADR 5030's probe: prints a document with each glyph filled by a tiling pattern written as a run
//! of its own whose `Fill` is the tiling's `VisualBrush` (ECMA-388 sections 12.1 and 13.4), with no
//! path of its outline and no trace run beside it, so that the PDF "Microsoft Print to PDF" makes of
//! it says whether the consumer paints a run's tiled brush and keeps the run's text.
//!
//! ```text
//! cargo run -p print-windows --example tiled_run_probe -- <document.pdf> <package.xps> [PRINTER]
//! ```
//!
//! Writes the package to `<package.xps>`, and, where a printer is named, spools the same job to
//! it on Letter paper. The package is the job's own (`PrintJob`, the one `quorra-print` runs) with
//! one setting no option of `quorra-print` reaches,
//! [`print_windows::job::PrintJob::set_tiled_brush_in_runs`]: the probe lives here, in an example
//! CI builds, so that the release binary carries no route ADR 4898's evidence has not cleared.
//!
//! A probe reports and does not judge: it prints each job's report and exits with the job's own
//! status, and what the printed PDF holds — its text and its ink — is read by `printed_check`.
#![expect(
    clippy::expect_used,
    clippy::print_stdout,
    reason = "a CI probe: a document that cannot be read stops it loudly, and the job's report is \
              its output"
)]

use print_windows::Paper;
use print_windows::job::{Output, PrintJob, Status};

fn main() {
    let mut arguments = std::env::args().skip(1);
    let usage = "usage: tiled_run_probe <document.pdf> <package.xps> [PRINTER]";
    let document = arguments.next().expect(usage);
    let package = arguments.next().expect(usage);
    let printer = arguments.next();
    let bytes = std::fs::read(&document).expect("the document reads");

    let mut dry = probe(&document, bytes.clone(), Output::Package, None);
    let mut status = dry.run();
    report("package", &dry);
    if let Some(written) = dry.package() {
        std::fs::write(&package, written).expect("the package is written");
        println!("package: written to {package}");
    }
    if status <= Status::Warned
        && let Some(printer) = printer
    {
        let mut spooled = probe(&document, bytes, Output::Queue, Some(printer));
        status = status.max(spooled.run());
        report("print", &spooled);
    }
    std::process::exit(status.code());
}

/// The job as the probe takes it: tiled glyphs as runs filled with their brush, Letter paper.
fn probe(name: &str, bytes: Vec<u8>, output: Output, printer: Option<String>) -> PrintJob {
    let mut job = PrintJob::open(name, bytes, None);
    job.set_tiled_brush_in_runs(true);
    job.set_paper(Some(Paper::Letter));
    job.set_output(output);
    job.set_printer(printer);
    job
}

fn report(stage: &str, job: &PrintJob) {
    for line in job.report() {
        println!("{stage}: {line}");
    }
    println!("{stage}: status {}", job.status().code());
}
