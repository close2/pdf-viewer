//! The window's conversion in the worker: run in a child, stopped by a kill, one at a time, and run
//! in this process only on a yes (ADRs 4441 to 4443).

use std::time::Instant;

use super::*;

/// The conversion every test asks for, which a one-page document reaches.
fn asked() -> Archiving {
    super::super::chosen("2b:as-if-printed").expect("a shipped profile")
}

fn document() -> pdf_syntax::FileBytes {
    super::super::tests::test_document().into()
}

/// Everything the converter says until the conversion ends, finished or stopped.
fn until_done(converter: &mut Converter) -> Vec<Arrived> {
    let began = Instant::now();
    let mut all = Vec::new();
    while began.elapsed() < Duration::from_secs(300) {
        let arrived = converter.collect();
        let done = arrived
            .iter()
            .any(|one| matches!(one, Arrived::Finished { .. } | Arrived::Stopped(_)));
        all.extend(arrived);
        if done {
            return all;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    panic!("the conversion did not end in 300 s: {all:#?}");
}

/// A program that never greets: started as the worker, it is a conversion that is still running
/// whenever the test looks, which is what a stop is tested against.
fn a_worker_that_never_answers(test: &str) -> PathBuf {
    use std::os::unix::fs::PermissionsExt as _;
    let directory =
        std::env::temp_dir().join(format!("viewer-host-runner-{}-{test}", std::process::id()));
    std::fs::create_dir_all(&directory).expect("a directory");
    let program = directory.join("quorra-transform-worker");
    std::fs::write(&program, "#!/bin/sh\nexec sleep 600\n").expect("the program");
    std::fs::set_permissions(&program, std::fs::Permissions::from_mode(0o755)).expect("executable");
    program
}

/// The worker's process, once it has been spawned.
fn spawned(converter: &Converter) -> u32 {
    let began = Instant::now();
    while began.elapsed() < Duration::from_secs(30) {
        if let Some(process) = converter.process_id() {
            return process;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    panic!("no worker was spawned in 30 s");
}

/// Whether `process` is still running: gone, or a zombie nobody has reaped yet, is not.
fn still_running(process: u32) -> bool {
    std::fs::read_to_string(format!("/proc/{process}/stat")).is_ok_and(|stat| {
        stat.rsplit_once(')')
            .is_some_and(|(_, rest)| !rest.trim_start().starts_with('Z'))
    })
}

/// A1751: a window's conversion runs in `quorra-transform-worker`, a process that is not the
/// window's, and its file comes back across the broker.
#[test]
fn a_conversion_runs_in_the_worker_and_its_file_comes_back() {
    let mut converter = Converter::new();
    let said = converter
        .start(
            DocumentId(1),
            PathBuf::from("drive.pdf"),
            document(),
            asked(),
            None,
            None,
        )
        .expect("started");
    assert!(said.contains(WORKER_PROGRAM), "{said}");
    let arrived = until_done(&mut converter);
    let process = arrived
        .iter()
        .find_map(|one| match one {
            Arrived::Started(process) => Some(*process),
            _ => None,
        })
        .expect("the worker's process was said");
    assert_ne!(process, std::process::id());
    let Some(Arrived::Finished { converted, path }) = arrived.last() else {
        panic!("{arrived:#?}");
    };
    assert_eq!(path, &PathBuf::from("drive.pdf"));
    let written = converted.written.as_deref().expect("a file was written");
    assert!(written.starts_with(b"%PDF-"), "{:#?}", converted.lines);
    assert!(
        converted
            .lines
            .iter()
            .any(|line| line.contains("under the profile \"as-if-printed\"")),
        "{:#?}",
        converted.lines
    );
    assert!(!converter.is_running());
    assert_eq!(converter.interval(), None);
}

/// A stop kills the worker, says so, and nothing is written.
#[test]
fn a_stop_ends_the_worker_and_writes_nothing() {
    let mut converter = Converter::with_worker(a_worker_that_never_answers("stop"));
    converter
        .start(
            DocumentId(1),
            PathBuf::from("drive.pdf"),
            document(),
            asked(),
            None,
            None,
        )
        .expect("started");
    let process = spawned(&converter);
    assert!(still_running(process));
    let said = converter.stop().expect("one was running");
    assert!(said.contains("nothing is written"), "{said}");
    let arrived = until_done(&mut converter);
    assert!(
        matches!(arrived.last(), Some(Arrived::Stopped(_))),
        "{arrived:#?}"
    );
    assert!(
        !arrived
            .iter()
            .any(|one| matches!(one, Arrived::Finished { .. })),
        "{arrived:#?}"
    );
    assert!(
        !still_running(process),
        "the worker {process} outlived its stop"
    );
    assert_eq!(converter.stop(), None, "nothing is left to stop");
}

/// A second conversion while one runs is refused, and the sentence names the one running and the
/// key that stops it.
#[test]
fn a_second_conversion_while_one_runs_is_refused_and_said() {
    let mut converter = Converter::with_worker(a_worker_that_never_answers("second"));
    let start = |converter: &mut Converter| {
        converter.start(
            DocumentId(1),
            PathBuf::from("drive.pdf"),
            document(),
            asked(),
            None,
            None,
        )
    };
    start(&mut converter).expect("the first starts");
    match start(&mut converter) {
        Err(NotStarted::Busy(said)) => {
            assert!(said.contains("one document at a time"), "{said}");
            assert!(said.contains(STOP_KEY), "{said}");
        }
        other => panic!("{other:?}"),
    }
    converter.stop();
    until_done(&mut converter);
    start(&mut converter).expect("the window is free again once it has stopped");
    converter.stop();
    until_done(&mut converter);
}

/// A missing worker asks; a no runs nothing and says so.
#[test]
fn a_missing_worker_asks_and_a_no_runs_nothing() {
    let mut converter =
        Converter::with_worker(PathBuf::from("/nonexistent/quorra-transform-worker"));
    let question = match converter.start(
        DocumentId(1),
        PathBuf::from("drive.pdf"),
        document(),
        asked(),
        None,
        None,
    ) {
        Err(NotStarted::WorkerMissing(question)) => question,
        other => panic!("{other:?}"),
    };
    assert!(
        question.reasons.contains("unconfined"),
        "{}",
        question.reasons
    );
    assert!(!converter.is_running());
    let said = converter.answer_unconfined(false, None);
    assert!(said.starts_with("nothing was converted"), "{said}");
    assert!(!converter.is_running());
    assert!(converter.collect().is_empty());
    assert_eq!(converter.interval(), None);
}

/// A missing worker asks; a yes converts in this process, and says that it did.
#[test]
fn a_missing_worker_asks_and_a_yes_converts_here() {
    let mut converter =
        Converter::with_worker(PathBuf::from("/nonexistent/quorra-transform-worker"));
    let started = converter.start(
        DocumentId(1),
        PathBuf::from("drive.pdf"),
        document(),
        asked(),
        None,
        None,
    );
    assert!(matches!(started, Err(NotStarted::WorkerMissing(_))));
    let said = converter.answer_unconfined(true, None);
    assert!(said.contains("in this process, unconfined"), "{said}");
    let arrived = until_done(&mut converter);
    let Some(Arrived::Finished { converted, .. }) = arrived.last() else {
        panic!("{arrived:#?}");
    };
    assert!(converted.written.is_some(), "{:#?}", converted.lines);
}

/// The sinks' commit and take-back (ADRs 3812, 4375), on this side: a pass's outputs reach the window only at its commit, and an
/// output taken back is not among them.
#[test]
fn a_pass_reaches_the_window_only_at_its_commit() {
    let committed = Arc::new(Mutex::new(Vec::new()));
    let staged = Staged {
        pass: Mutex::new(Vec::new()),
        committed: Arc::clone(&committed),
    };
    staged
        .open("archive.pdf")
        .expect("open")
        .write_all(b"%PDF-")
        .expect("write");
    staged
        .open("taken-back.pdf")
        .expect("open")
        .write_all(b"part")
        .expect("write");
    assert!(
        committed.lock().expect("lock").is_empty(),
        "nothing before the commit"
    );
    staged.discard("taken-back.pdf").expect("taken back");
    staged.commit().expect("commit");
    assert_eq!(
        *committed.lock().expect("lock"),
        vec![("archive.pdf".to_owned(), b"%PDF-".to_vec())]
    );
    let dropped = Staged {
        pass: Mutex::new(Vec::new()),
        committed: Arc::new(Mutex::new(Vec::new())),
    };
    dropped
        .open("archive.pdf")
        .expect("open")
        .write_all(b"%PDF-")
        .expect("write");
    let kept = Arc::clone(&dropped.committed);
    drop(dropped);
    assert!(
        kept.lock().expect("lock").is_empty(),
        "a pass never committed leaves nothing"
    );
}
