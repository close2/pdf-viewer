//! `quorra-print --confined` (RFC 0017 section 4.4, ADR 5077): the job run in a worker, which is the
//! same program, every call into the print system put to the broker, and the same report and
//! package as the job run in-process. On any system; what holds the worker on Windows — the job
//! object's ceiling and win32k refused — is CI's `print-windows` job's, through
//! `examples/confinement_probe.rs` (ADRs 5078 and 5079).
#![expect(
    clippy::expect_used,
    reason = "test code: a fixture that cannot exercise the rule must fail loudly rather than pass \
              by doing nothing"
)]

#[path = "support/fixtures.rs"]
#[expect(dead_code, reason = "these tests print two of the shared fixtures")]
mod fixtures;

use std::path::PathBuf;
use std::process::Command;

use print_windows::confined::{Confined, ConfinedError};

/// A directory of this test's own, emptied first.
fn scratch(name: &str) -> PathBuf {
    let directory =
        std::env::temp_dir().join(format!("quorra-confined-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&directory);
    std::fs::create_dir_all(&directory).expect("a scratch directory");
    directory
}

/// The program's exit status, standard output and standard error for `arguments`.
fn run(arguments: &[&str]) -> (i32, String, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_quorra-print"))
        .args(arguments)
        .output()
        .expect("quorra-print runs");
    (
        out.status.code().expect("an exit status"),
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

/// The report's lines but its confinement line, which is the one a confined run changes.
fn but_confinement(report: &str) -> Vec<&str> {
    report
        .lines()
        .filter(|line| !line.starts_with("confinement: ") && !line.starts_with("dry run: "))
        .collect()
}

#[test]
fn a_confined_dry_run_writes_the_package_and_the_report_the_process_writes() {
    let directory = scratch("dry-run");
    for (name, bytes) in [
        ("form", fixtures::filled_form()),
        ("vector", fixtures::vector_page()),
    ] {
        let document = directory.join(format!("{name}.pdf"));
        std::fs::write(&document, bytes).expect("the fixture writes");
        let document = document.to_string_lossy();
        let here = directory.join(format!("{name}-here.xps"));
        let there = directory.join(format!("{name}-there.xps"));
        let (status, report, errors) = run(&["--dry-run", &here.to_string_lossy(), &document]);
        assert_eq!(status, 0, "{report}{errors}");
        let (confined_status, confined_report, confined_errors) = run(&[
            "--confined",
            "--dry-run",
            &there.to_string_lossy(),
            &document,
        ]);
        assert_eq!(confined_status, 0, "{confined_report}{confined_errors}");
        assert_eq!(
            but_confinement(&confined_report),
            but_confinement(&report),
            "the worker's report is the job's"
        );
        assert_eq!(
            std::fs::read(&there).expect("the broker wrote the worker's package"),
            std::fs::read(&here).expect("the process wrote its package"),
            "{name}: the worker's package is the process's, byte for byte"
        );
        assert!(
            confined_report.contains("confinement: the document is read in a worker process"),
            "{confined_report}"
        );
        // Off Windows nothing holds the worker, and the line says each layer is open.
        if !cfg!(windows) {
            for open in [
                "no job object holds its memory",
                "win32k is not refused to it",
                "its token is not restricted",
                "its file system and network are not closed",
            ] {
                assert!(confined_report.contains(open), "{open}: {confined_report}");
            }
        }
    }
}

#[test]
fn a_confined_job_asks_the_broker_for_its_queue_and_reports_what_the_broker_answered() {
    let directory = scratch("queue");
    let document = directory.join("form.pdf");
    std::fs::write(&document, fixtures::filled_form()).expect("the fixture writes");
    let document = document.to_string_lossy();
    let (status, report, _) = run(&[&document]);
    let (confined_status, confined_report, errors) = run(&["--confined", &document]);
    assert_eq!(confined_status, status, "{confined_report}{errors}");
    assert_eq!(but_confinement(&confined_report), but_confinement(&report));
    if !cfg!(windows) {
        // The worker asked the broker for the printers, and the broker's answer — no print system
        // here — came back as the error the job words.
        assert_eq!(confined_status, 7, "{confined_report}");
        assert!(
            confined_report.contains("this build has no Windows print system"),
            "{confined_report}"
        );
    }
}

#[test]
fn a_confined_json_report_names_the_worker_and_a_job_that_chooses_is_confined_too() {
    let directory = scratch("json");
    let document = directory.join("form.pdf");
    std::fs::write(&document, fixtures::filled_form()).expect("the fixture writes");
    let document = document.to_string_lossy();
    let out = directory.join("form.xps");
    let (status, report, errors) = run(&[
        "--confined",
        "--report",
        "json",
        "--dry-run",
        &out.to_string_lossy(),
        &document,
    ]);
    assert_eq!(status, 0, "{report}{errors}");
    let object: serde_json::Value = serde_json::from_str(report.trim()).expect("one JSON object");
    assert!(
        object["confinement"]
            .as_str()
            .is_some_and(|line| line.contains("worker")),
        "{object}"
    );
    assert_eq!(object["status"], 0);
    assert_eq!(object["document"], document.as_ref());
    // ADR 5198: the start's stages, each a whole number of microseconds, and the job's.
    for stage in ["profile_us", "created_us", "hello_us", "served_us"] {
        assert!(object["worker"][stage].is_u64(), "{stage}: {object}");
    }
    let (status, report, errors) = run(&[
        "--unconfined",
        "--report",
        "json",
        "--dry-run",
        &out.to_string_lossy(),
        &document,
    ]);
    assert_eq!(status, 0, "{report}{errors}");
    let object: serde_json::Value = serde_json::from_str(report.trim()).expect("one JSON object");
    assert_eq!(object["worker"], serde_json::Value::Null, "{object}");
    // ADR 5238: a job that chooses is confined as any job is. Here the worker's first call, for
    // the printers, is answered by a broker with no print system, as the job in this process is.
    let (status, chose, errors) = run(&["--confined", "--choose", &document]);
    let (unconfined_status, unconfined, _) = run(&["--unconfined", "--choose", &document]);
    assert_eq!(status, unconfined_status, "{chose}{errors}");
    assert_eq!(but_confinement(&chose), but_confinement(&unconfined));
}

#[test]
fn a_worker_that_ends_without_its_report_is_said_with_its_exit_and_its_last_words() {
    // A worker that dies before its hello, saying why on its standard error.
    let mut command = if cfg!(windows) {
        let mut command = Command::new("cmd");
        command.args(["/C", "echo out of its depth 1>&2 & exit 3"]);
        command
    } else {
        let mut command = Command::new("sh");
        command.args(["-c", "echo 'out of its depth' >&2; exit 3"]);
        command
    };
    // Without the policy: `cmd.exe` imports `user32.dll`, which a process created with win32k
    // refused cannot load, and this test is about a worker's death, not about its start.
    let ended = Confined::start(
        &mut command,
        print_windows::confined::MEMORY_CEILING,
        print_windows::confined::Win32kAtStart::Open,
        print_windows::confined::TokenAtStart::Full,
        None,
    )
    .expect_err("a worker that ends unheard does not greet");
    let ConfinedError::Ended { ended, said, .. } = &ended else {
        panic!("not an end: {ended}");
    };
    assert_eq!(ended, "exit code 0x3");
    assert_eq!(said, ": out of its depth");
}

/// Every layer held is the whole line, with nothing open after it (ADR 5221): the restricted token
/// is named beside the others, and one not restricted is named as open with its reason.
#[test]
fn a_confinement_line_names_the_restricted_token_and_ends_where_nothing_is_open() {
    use print_windows::confined::{Container, Installed, Token, Win32k};
    let mut installed = Installed {
        job_object: Some(5 << 30),
        win32k: Win32k::Refused,
        token: Token::Restricted,
        container: Container::Inside,
    };
    let line = installed.sentence();
    assert!(
        line.contains("a restricted token holds no privilege but the traverse check's"),
        "{line}"
    );
    assert!(
        line.ends_with("closes its file system and network to it"),
        "{line}"
    );
    installed.token = Token::NotRestricted("its token holds privileges".to_owned());
    let line = installed.sentence();
    assert!(
        line.ends_with("; its token is not restricted (its token holds privileges)"),
        "{line}"
    );
}
