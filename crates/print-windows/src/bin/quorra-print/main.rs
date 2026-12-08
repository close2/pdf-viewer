//! `quorra-print`: a PDF printed on Windows with no window, through the Print Document Package
//! API (RFC 0017 section 4.2 and section 4.3's silent mode, ADRs 4526 and 4527).
//!
//! ```text
//! quorra-print [options] FILE.pdf...
//! ```
//!
//! Each document is one job: read by `viewer-core` under the print intent, its losses decided at
//! the reader's level (ADR 4512), written by `print-job` as one XPS package, and handed to the
//! named or the default queue — or, under `--dry-run OUT`, written to a file on any system. The
//! report goes to standard output; the exit status is RFC 0017 section 4.2's, and for several documents
//! the largest of theirs. `--choose` opens the system's print dialog first (ADR 4541), `--wait`
//! follows each job in the queue (ADR 4543), and `--password-stdin` reads §7.6's password from
//! standard input (ADR 4544). `--max-spool` holds the package to a budget (ADR 4709),
//! `--no-fallback` refuses a region XPS cannot hold (ADR 4710), `--raster` sends every page as the
//! oracle's raster (ADR 4975), and `--report json` writes each
//! document's report as one JSON object (ADR 4711). The options RFC 0017 section 6 places in a later phase answer status
//! 9 and name the phase, rather than printing as though they had been honoured.
//!
//! The job is the library's (`print_windows::job`, ADR 4585), which `viewer-ffi`'s
//! `quorra_print_*` drives as well; this program reads its command line and its files, sets the
//! job one setting at a time, and prints the job's report. It holds no `unsafe`: every Windows
//! call is the library's, and takes only bytes the library wrote, names and settings.
#![forbid(unsafe_code)]
#![expect(
    clippy::print_stdout,
    clippy::print_stderr,
    reason = "a command-line program: its report and its usage are its output"
)]

mod confined;
mod options;

use std::num::NonZeroU32;

use options::{Options, Refusal};
use print_windows::job::{Output, PrintJob, Status};

/// RFC 0017 section 4.4's stated loss, said on every run: what confines this program here.
#[cfg(windows)]
pub(crate) const CONFINEMENT: &str = "Windows confinement is not installed (RFC 0017 section 4.4): \
    decoders run in the worker process under the request deadline and MAX_PIXELS, and the \
    document is interpreted in this process; --confined reads it in a confined worker";

/// RFC 0017 section 4.4's line where the program is built for another system, which spools nothing.
#[cfg(not(windows))]
pub(crate) const CONFINEMENT: &str = "Windows confinement is not installed (RFC 0017 section 4.4), and \
    this build is not for Windows: decoders run in the worker process, and the document is \
    interpreted in this process";

fn main() {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    if arguments.first().map(String::as_str) == Some(print_windows::confined::WORKER_ARGUMENT) {
        std::process::exit(confined::worker());
    }
    let options = match options::parse(&arguments) {
        Ok(options) => options,
        Err(Refusal::Help) => {
            println!("{}", options::USAGE);
            std::process::exit(Status::Printed.code());
        }
        Err(Refusal::Usage(why)) => {
            eprintln!("quorra-print: {why}\n{}", options::USAGE);
            std::process::exit(Status::Usage.code());
        }
        Err(Refusal::NotBuilt { option, phase }) => {
            eprintln!(
                "quorra-print: {option} is not built yet: RFC 0017 section 6 builds it in phase {phase}, \
                 and nothing was printed"
            );
            std::process::exit(Status::NotBuilt.code());
        }
    };
    let password = if options.password_stdin {
        match read_password() {
            Ok(password) => Some(password),
            Err(error) => {
                eprintln!("quorra-print: --password-stdin: standard input was not read: {error}");
                std::process::exit(Status::Unopened.code());
            }
        }
    } else {
        None
    };
    let mut worst = Status::Printed;
    for file in &options.files {
        let (lines, status, report) = job(file, &options, password.as_ref());
        if options.json {
            // One object a document, one to a line (ADR 4711 point 1), so a reader of several
            // documents' reports splits them at line ends.
            println!("{report}");
        } else {
            for line in &lines {
                println!("{line}");
            }
            println!("status: {}", status.code());
        }
        worst = worst.max(status);
    }
    std::process::exit(worst.code());
}

/// One document's job: its file read, the job run — here, or under `--confined` in a worker
/// (ADR 5077) — and, under `--dry-run`, its package written to the file named. Answers the
/// report's lines, the status, and the report as ADR 4711's object.
fn job(
    path: &str,
    options: &Options,
    password: Option<&viewer_core::Secret>,
) -> (Vec<String>, Status, serde_json::Value) {
    let bytes = match std::fs::read(path) {
        Ok(bytes) => bytes,
        Err(error) => {
            let lines = vec![
                format!("document: {path}"),
                format!("confinement: {CONFINEMENT}"),
                format!("the file cannot be read: {error}"),
            ];
            let report = not_run(
                path,
                Status::Unopened,
                &lines[2],
                &lines,
                options,
                CONFINEMENT,
            );
            return (lines, Status::Unopened, report);
        }
    };
    let ran = if options.confined {
        match confined::run(path, &bytes, password) {
            Ok(ran) => ran,
            Err((confinement, why)) => {
                let lines = vec![
                    format!("document: {path}"),
                    format!("confinement: {confinement}"),
                    format!("the document was not read: {why}"),
                ];
                let report = not_run(
                    path,
                    Status::Unopened,
                    &lines[2],
                    &lines,
                    options,
                    &confinement,
                );
                return (lines, Status::Unopened, report);
            }
        }
    } else {
        run(
            path,
            bytes,
            options,
            password,
            CONFINEMENT,
            Box::new(print_windows::system::ThisProcess),
        )
    };
    dry_run(ran, options)
}

/// A job run, before its dry run's file is written.
pub(crate) struct Ran {
    /// The report's lines.
    pub(crate) lines: Vec<String>,
    /// The job's status.
    pub(crate) status: Status,
    /// ADR 4711's object, without the fields the dry run decides.
    pub(crate) report: serde_json::Value,
    /// The package, where `--dry-run` takes it and the job reached one.
    pub(crate) package: Option<Vec<u8>>,
}

/// The job itself on `bytes`, its Windows calls made through `system`, its report saying
/// `confinement`: the library's job set from the options and run.
pub(crate) fn run(
    path: &str,
    bytes: Vec<u8>,
    options: &Options,
    password: Option<&viewer_core::Secret>,
    confinement: &str,
    system: Box<dyn print_windows::system::PrintSystem>,
) -> Ran {
    let mut lines = vec![
        format!("document: {path}"),
        format!("confinement: {confinement}"),
    ];
    let mut job = PrintJob::open(&job_name(path), bytes, password);
    job.set_system(system);
    job.set_printer(options.printer.clone());
    job.set_copies(options.copies.and_then(NonZeroU32::new));
    job.set_duplex(options.duplex);
    job.set_pages(options.pages.clone());
    job.set_paper(options.paper);
    job.set_paper_by_page(options.paper_by_page);
    job.set_tray(options.tray.clone());
    job.set_collate(options.collate.then_some(true));
    job.set_scaling(options.scaling);
    job.set_pages_per_sheet(options.per_sheet);
    if job.set_dpi(options.dpi).is_err() {
        // `options::parse` holds `--dpi` to the same range, so this is a usage error it already
        // refused; said rather than assumed.
        let why = "--dpi is outside the range the job takes";
        lines.push(why.to_owned());
        let report = not_run(path, Status::Usage, why, &lines, options, confinement);
        return Ran {
            lines,
            status: Status::Usage,
            report,
            package: None,
        };
    }
    job.set_jpeg_passthrough(options.jpeg_passthrough);
    job.set_native_colour(options.native_colour);
    job.set_restrictions(options.level);
    job.set_wait(options.wait);
    job.set_max_spool(options.max_spool);
    job.set_no_fallback(options.no_fallback);
    job.set_raster(options.raster);
    job.set_route(options.route);
    if options.dry_run.is_some() {
        job.set_output(Output::Package);
    }
    if options.choose {
        // A stop is recorded in the job, and `run` answers it.
        drop(job.choose_printer());
    }
    let status = job.run();
    lines.extend_from_slice(job.report());
    let package = if options.dry_run.is_some() && job.stop().is_none() {
        job.package().map(<[u8]>::to_vec)
    } else {
        None
    };
    let mut report = job.report_json();
    if let Some(object) = report.as_object_mut() {
        object.insert("document".to_owned(), path.into());
        object.insert("confinement".to_owned(), confinement.into());
    }
    Ran {
        lines,
        status,
        report,
        package,
    }
}

/// The job's name in the queue: the file's, without its directory.
pub(crate) fn job_name(path: &str) -> String {
    std::path::Path::new(path).file_name().map_or_else(
        || path.to_owned(),
        |name| name.to_string_lossy().into_owned(),
    )
}

/// `--dry-run`'s file written from the package the job reached, and the report's last fields.
fn dry_run(ran: Ran, options: &Options) -> (Vec<String>, Status, serde_json::Value) {
    let Ran {
        mut lines,
        mut status,
        mut report,
        package,
    } = ran;
    let mut dry_run = serde_json::Value::Null;
    if let (Some(out), Some(package)) = (&options.dry_run, package) {
        let written = match std::fs::write(out, package) {
            Ok(()) => {
                lines.push(format!(
                    "dry run: the {} is written to {out}",
                    match options.route {
                        print_windows::job::Route::Xps => "package",
                        print_windows::job::Route::Gdi => "GDI band stream",
                    }
                ));
                None
            }
            Err(error) => {
                lines.push(format!("dry run: {out} could not be written: {error}"));
                status = Status::Unsent;
                Some(error.to_string())
            }
        };
        dry_run = serde_json::json!({ "path": out, "error": written });
    }
    if let Some(object) = report.as_object_mut() {
        object.insert("dry_run".to_owned(), dry_run);
        // The program's status, which a dry run's unwritten file makes 7 after the job's own.
        object.insert("status".to_owned(), status.code().into());
        object.insert("lines".to_owned(), lines.clone().into());
    }
    (lines, status, report)
}

/// ADR 4711's object for a job that never ran — its file not read, or a setting it refused:
/// every field the schema states, those only a run knows `null` or empty.
pub(crate) fn not_run(
    path: &str,
    status: Status,
    why: &str,
    lines: &[String],
    options: &Options,
    confinement: &str,
) -> serde_json::Value {
    serde_json::json!({
        "schema": print_windows::job::REPORT_SCHEMA,
        "status": status.code(),
        "stage": "stopped",
        "stopped": why,
        "printer": options.printer,
        "route": options.route.word(),
        "dpi": null,
        "pages": null,
        "bytes": {
            "predicted": null,
            "sent": null,
            "max_spool": options
                .max_spool
                .unwrap_or(print_windows::job::DEFAULT_MAX_SPOOL)
                .get(),
        },
        "losses": [],
        "restrictions": [],
        "notes": [],
        "fallbacks": [],
        "lines": lines,
        "document": path,
        "confinement": confinement,
        "dry_run": null,
    })
}

/// §7.6.4.1's password, the first line of standard input without its line ending, read once for
/// every document (ADR 4544). It never passes through the command line, where any process on the
/// machine could read it. An empty input is the empty password, as a document with no user
/// password is opened with.
fn read_password() -> std::io::Result<viewer_core::Secret> {
    let mut line = String::new();
    std::io::stdin().read_line(&mut line)?;
    // Cut in place, so the password is never copied into a second buffer.
    let kept = line.trim_end_matches(['\n', '\r']).len();
    line.truncate(kept);
    Ok(viewer_core::Secret::from(line))
}
