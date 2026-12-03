//! A panic in `quorra-transform` is status 6 and leaves no staged file beside a name, under
//! whatever panic strategy the binary was built with (2472-T03, A1412, ADRs 4048 and 4378).
//!
//! The panic hook removes the pass's hidden files and exits before the strategy is applied, so a
//! build that unwinds, which is the one this test runs, takes the same path the installed
//! `panic = "abort"` build takes: no destructor is reached in either.

#![expect(
    clippy::expect_used,
    clippy::print_stderr,
    reason = "test code: a fixture that cannot run must fail loudly, and a skipped test says so"
)]
#![expect(
    clippy::arithmetic_side_effects,
    reason = "a fixture's object numbers are sums of a handful of small counts"
)]

use std::path::{Path, PathBuf};
use std::process::Command;

/// A document of three empty pages, its cross-reference table at the offsets it states.
fn three_pages() -> Vec<u8> {
    let objects = [
        "<< /Type /Catalog /Pages 2 0 R >>",
        "<< /Type /Pages /Kids [3 0 R 4 0 R 5 0 R] /Count 3 /MediaBox [0 0 200 200] >>",
        "<< /Type /Page /Parent 2 0 R >>",
        "<< /Type /Page /Parent 2 0 R >>",
        "<< /Type /Page /Parent 2 0 R >>",
    ];
    let mut file = b"%PDF-1.7\n".to_vec();
    let mut offsets = Vec::new();
    for (at, object) in objects.iter().enumerate() {
        offsets.push(file.len());
        file.extend_from_slice(format!("{} 0 obj\n{object}\nendobj\n", at + 1).as_bytes());
    }
    let table = file.len();
    file.extend_from_slice(
        format!("xref\n0 {}\n0000000000 65535 f \n", objects.len() + 1).as_bytes(),
    );
    for offset in offsets {
        file.extend_from_slice(format!("{offset:010} 00000 n \n").as_bytes());
    }
    file.extend_from_slice(
        format!(
            "trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{table}\n%%EOF\n",
            objects.len() + 1
        )
        .as_bytes(),
    );
    file
}

/// A fresh directory under the system's temporary one.
fn scratch(label: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "pdf-transform-panics-{}-{label}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("the temporary directory is writable");
    dir
}

/// Every file in `at`, by name.
fn listed(at: &Path) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(at)
        .expect("the directory reads")
        .map(|entry| {
            entry
                .expect("an entry")
                .file_name()
                .to_string_lossy()
                .into_owned()
        })
        .collect();
    names.sort();
    names
}

#[test]
fn a_panic_after_an_output_is_staged_is_status_six_and_leaves_no_hidden_file() {
    if !cfg!(debug_assertions) {
        eprintln!(
            "skipped: QUORRA_TRANSFORM_PANIC_AFTER_OPEN is a debug build's seam, and this build \
             has no debug assertions"
        );
        return;
    }
    for route in [None, Some("--in-process")] {
        let dir = scratch(route.map_or("worker", |_| "here"));
        std::fs::write(dir.join("in.pdf"), three_pages()).expect("the input is written");
        std::fs::write(dir.join("out-2.pdf"), b"keep").expect("the earlier file is written");
        let mut command = Command::new(env!("CARGO_BIN_EXE_quorra-transform"));
        command
            .args(["split", "in.pdf", "-o", "out-%d.pdf"])
            .current_dir(&dir)
            .env("QUORRA_TRANSFORM_PANIC_AFTER_OPEN", "1");
        if let Some(route) = route {
            command.arg(route);
        }
        let output = command.output().expect("the program runs");
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert_eq!(
            output.status.code(),
            Some(6),
            "{route:?}: a panic is status 6, never 101 or a signal; stderr: {stderr}"
        );
        assert!(
            stderr.contains("QUORRA_TRANSFORM_PANIC_AFTER_OPEN"),
            "{route:?}: the panic's message is printed: {stderr}"
        );
        assert_eq!(
            listed(&dir),
            ["in.pdf", "out-2.pdf"],
            "{route:?}: a staged file was left, or an output put in place"
        );
        assert_eq!(
            std::fs::read(dir.join("out-2.pdf")).expect("the earlier file reads"),
            b"keep"
        );
        std::fs::remove_dir_all(&dir).expect("the directory is removable");
    }
}
