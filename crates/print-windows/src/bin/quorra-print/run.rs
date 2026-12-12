//! The job one document is, run from `quorra-print`'s options: shared by the program, which runs it
//! in-process or brokers it, and by `quorra-print-worker`, which runs it confined (ADR 5157).

use std::num::NonZeroU32;

use print_windows::job::{Output, PrintJob, Status};

use crate::options::Options;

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
    let mut job = PrintJob::open_with(&job_name(path), bytes, password, system);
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
    job.set_restriction_list(&options.operations, options.losses);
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
