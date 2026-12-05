//! `quorra-print` run as a person runs it, on any system: `--dry-run` writes the package the queue
//! would be given, and these tests read it back (ADR 4428 point 1, ADR 4527). The spool itself is
//! Windows', and CI's `windows-latest` job prints these documents to "Microsoft Print to PDF".
#![expect(
    clippy::expect_used,
    reason = "test code: a fixture that cannot exercise the rule must fail loudly rather than pass \
              by doing nothing"
)]

#[path = "support/fixtures.rs"]
mod fixtures;

use std::path::PathBuf;
use std::process::Command;

/// A directory of this test's own, emptied first.
fn scratch(name: &str) -> PathBuf {
    let directory =
        std::env::temp_dir().join(format!("quorra-print-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&directory);
    std::fs::create_dir_all(&directory).expect("a scratch directory");
    directory
}

/// The program's exit status and standard output for `arguments`.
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

/// `bytes` written as `name` under `directory`, as a path string.
fn file(directory: &std::path::Path, name: &str, bytes: &[u8]) -> String {
    let path = directory.join(name);
    std::fs::write(&path, bytes).expect("the fixture writes");
    path.to_string_lossy().into_owned()
}

#[test]
fn pdfium_932s_shape_dry_runs_to_a_package_holding_every_field_value() {
    let directory = scratch("form");
    let form = file(&directory, "form.pdf", &fixtures::filled_form());
    let out = directory.join("form.xps");
    let out = out.to_string_lossy();
    let (status, report, errors) = run(&["--dry-run", &out, &form]);
    assert_eq!(status, 0, "{report}{errors}");
    assert!(
        report.contains("confinement: Windows confinement is not installed"),
        "{report}"
    );
    let package = std::fs::read(out.as_ref()).expect("the package was written");
    let pages = print_job::xps::read_pages(&package, &print_job::xps::Limits::default())
        .expect("the package reads back");
    assert_eq!(pages.len(), 1);
    let read: String = pages[0]
        .glyphs
        .iter()
        .map(|glyph| glyph.text.as_str())
        .collect();
    for value in fixtures::VALUES {
        assert!(read.contains(value), "{value} in {read:?}");
    }
}

#[test]
fn table_147s_copies_and_duplex_are_the_tickets_unless_an_option_says_otherwise() {
    let directory = scratch("vector");
    let page = file(&directory, "vector.pdf", &fixtures::vector_page());
    let out = directory.join("vector.xps").to_string_lossy().into_owned();
    let (status, report, errors) = run(&["--dry-run", &out, &page]);
    assert_eq!(status, 0, "{report}{errors}");
    assert!(report.contains("copies: 2 (Table 147)"), "{report}");
    assert!(report.contains("duplex: Simplex (Table 147)"), "{report}");
    assert!(report.contains("paper: the queue's DEVMODE"), "{report}");
    let (status, report, _) = run(&[
        "--dry-run",
        &out,
        "--copies",
        "3",
        "--paper",
        "Letter",
        &page,
    ]);
    assert_eq!(status, 0, "{report}");
    assert!(report.contains("copies: 3 (option)"), "{report}");
    assert!(report.contains("paper: Letter (option)"), "{report}");
    let read = print_job::xps::read_pages(
        &std::fs::read(&out).expect("the package was written"),
        &print_job::xps::Limits::default(),
    )
    .expect("the package reads back");
    let text: String = read[0]
        .glyphs
        .iter()
        .map(|glyph| glyph.text.as_str())
        .collect();
    assert_eq!(text.replace(' ', ""), fixtures::LINE.replace(' ', ""));
}

#[test]
fn a_silent_job_refuses_a_loss_unless_the_reader_states_a_level() {
    let directory = scratch("stamp");
    let stamp = file(&directory, "stamp.pdf", &fixtures::unprintable_stamp());
    let out = directory.join("stamp.xps").to_string_lossy().into_owned();
    let (status, report, _) = run(&["--dry-run", &out, &stamp]);
    assert_eq!(status, 5, "{report}");
    assert!(report.contains("refused: page 1: "), "{report}");
    assert!(!std::path::Path::new(&out).exists(), "nothing was written");
    let (status, report, _) = run(&["--dry-run", &out, "--restrictions", "on", &stamp]);
    assert_eq!(status, 4, "{report}");
    let (status, report, _) = run(&["--dry-run", &out, "--restrictions=warn", &stamp]);
    assert_eq!(status, 1, "{report}");
    assert!(report.contains("printed with a loss: page 1: "), "{report}");
    let (status, report, _) = run(&["--dry-run", &out, "--restrictions=off", &stamp]);
    assert_eq!(status, 0, "{report}");
}

#[test]
fn each_status_is_rfc_0017s() {
    let directory = scratch("statuses");
    let form = file(&directory, "form.pdf", &fixtures::filled_form());
    assert_eq!(run(&[]).0, 2, "no document");
    assert_eq!(run(&["--copies", "0", &form]).0, 2, "a malformed option");
    assert_eq!(run(&["--help"]).0, 0);
    let (status, _, errors) = run(&["--choose", &form]);
    assert_eq!(status, 9, "{errors}");
    assert!(errors.contains("not built yet"), "{errors}");
    let missing = directory.join("missing.pdf");
    assert_eq!(run(&[&missing.to_string_lossy()]).0, 3, "no such file");
    let broken = file(&directory, "broken.pdf", b"not a PDF at all");
    assert_eq!(run(&[&broken]).0, 3, "not a document");
    let out = directory.join("x.xps").to_string_lossy().into_owned();
    assert_eq!(
        run(&["--dry-run", &out, "--pages", "2", &form]).0,
        2,
        "no such page"
    );
}

/// Off Windows the job is checked and written up to the spool, and then says why it stops.
#[cfg(not(windows))]
#[test]
fn off_windows_a_spool_is_status_7_and_says_why() {
    let directory = scratch("spool");
    let form = file(&directory, "form.pdf", &fixtures::filled_form());
    let (status, report, _) = run(&[&form]);
    assert_eq!(status, 7, "{report}");
    assert!(
        report.contains("this build has no Windows print system"),
        "{report}"
    );
}
