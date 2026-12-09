//! The print job held in a confined worker and driven a step at a time (ADR 5254): the C ABI's
//! job, whose document is opened, read and written as a package in `quorra-print-worker` while
//! the caller sets, steps and reads it as it would the job in its own process.
//!
//! Each test drives the same document through the same steps twice, once in this process and once
//! in the worker, and holds every reader to the same answer. The package is the caller's
//! ([`Output::Package`]) and no step puts a question to a person, so nothing reaches a queue or a
//! dialog, and every test holds where the code runs: on Windows the worker is started in its
//! `AppContainer`, which CI's `print-windows` job has granted the build directory (ADR 5253).

#[path = "support/fixtures.rs"]
#[expect(dead_code, reason = "these tests use two of the shared fixtures")]
mod fixtures;

use std::path::Path;

use print_windows::job::{Delivered, Level, Output, Prepared, PrintJob, Stage, Status};

/// The worker program cargo built beside this test's binary.
fn worker() -> &'static Path {
    Path::new(env!("CARGO_BIN_EXE_quorra-print-worker"))
}

/// `bytes` opened twice, here and in the worker, as jobs whose package the caller takes, each set
/// by `set`.
fn both(bytes: &[u8], set: impl Fn(&mut PrintJob)) -> (PrintJob, PrintJob) {
    let mut here = PrintJob::open("fixture.pdf", bytes.to_vec(), None);
    let mut there = PrintJob::open_confined("fixture.pdf", bytes, None, Some(worker()));
    for job in [&mut here, &mut there] {
        job.set_output(Output::Package);
        set(job);
    }
    (here, there)
}

/// Every reader a C caller reads, the same of both jobs.
fn alike(here: &PrintJob, there: &PrintJob) {
    assert_eq!(there.stage(), here.stage(), "{:?}", there.report());
    assert_eq!(there.status(), here.status());
    assert_eq!(there.report(), here.report());
    assert_eq!(there.losses(), here.losses());
    assert_eq!(there.restrictions(), here.restrictions());
    assert_eq!(there.question(), here.question());
    assert_eq!(there.stop(), here.stop());
    assert_eq!(
        there.package(),
        here.package(),
        "the package, byte for byte"
    );
}

/// A clean page, prepared and handed over step by step, reads the same in the worker as here,
/// package and all, and the worker's job says what confines it.
#[test]
fn a_job_in_a_worker_is_stepped_and_read_as_the_job_here_is() {
    let (mut here, mut there) = both(&fixtures::vector_page(), |_| {});
    alike(&here, &there);
    assert_eq!(here.confinement(), None);
    let confinement = there.confinement().expect("the worker's job is confined");
    if cfg!(windows) {
        for held in [
            "a job object holds its committed memory to",
            "win32k's system calls are refused to it",
            "a restricted token holds no privilege",
            "an AppContainer with no capability closes its file system and network to it",
        ] {
            assert!(confinement.contains(held), "{held}: {confinement}");
        }
    } else {
        assert!(
            confinement.starts_with("the document is read in a worker process"),
            "{confinement}"
        );
    }
    assert_eq!(there.prepare(), Ok(Prepared::Ready));
    assert_eq!(here.prepare(), Ok(Prepared::Ready));
    alike(&here, &there);
    assert!(there.package().is_some_and(|package| !package.is_empty()));
    assert_eq!(there.deliver(), Ok(Delivered::Package));
    assert_eq!(here.deliver(), Ok(Delivered::Package));
    alike(&here, &there);
    assert_eq!(there.stage(), Stage::Delivered);
    // The report the worker's job wrote, as the job here writes its own.
    assert_eq!(there.report_json()["stage"], here.report_json()["stage"]);
    assert_eq!(there.report_json()["status"], 0);
    // A step out of order is the same usage stop in both.
    assert_eq!(
        there.answer(true).expect_err("no question waits"),
        here.answer(true).expect_err("no question waits")
    );
    alike(&here, &there);
}

/// The one question crosses as data, and the caller's answer decides in the worker as here; a
/// silent job's refusal and `run`'s status are the same too.
#[test]
fn a_question_crosses_and_the_answer_decides_in_the_worker() {
    let stamp = fixtures::unprintable_stamp();
    let (mut here, mut there) = both(&stamp, |job| job.set_interactive(true));
    assert_eq!(there.prepare(), Ok(Prepared::Asking));
    assert_eq!(here.prepare(), Ok(Prepared::Asking));
    alike(&here, &there);
    assert!(there.question().is_some());
    there.answer(true).expect("a yes prints");
    here.answer(true).expect("a yes prints");
    alike(&here, &there);
    assert_eq!(there.status(), Status::Warned);

    let (mut here, mut there) = both(&stamp, |job| job.set_restrictions(Some(Level::On)));
    assert_eq!(there.run(), here.run());
    alike(&here, &there);
    assert_eq!(there.stage(), Stage::Stopped);
}

/// A document that does not open stops the worker's job as it stops the job here; a worker that
/// is not there stops the job with status 3, naming the program.
#[test]
fn a_document_that_does_not_open_and_a_worker_that_is_not_there_are_stops() {
    let (here, there) = both(b"not a PDF at all", |_| {});
    alike(&here, &there);
    assert_eq!(there.status(), Status::Unopened);

    let missing = worker().with_file_name("no-such-print-worker");
    let mut job = PrintJob::open_confined("fixture.pdf", b"%PDF-1.7", None, Some(&missing));
    assert_eq!(job.status(), Status::Unopened);
    assert_eq!(job.stage(), Stage::Stopped);
    let said = job.report().join("\n");
    assert!(said.contains("no-such-print-worker"), "{said}");
    assert_eq!(job.prepare().expect_err("stopped").status, Status::Unopened);
}
