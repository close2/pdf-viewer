//! The test of `writer.rs` that starts the program, which lives with the program because
//! `CARGO_BIN_EXE_` names only a package's own binaries (ADR 5725's fourth step).

#[path = "../../pdf-transform/tests/support/mod.rs"]
mod support;

use std::process::Command;

use support::committed;

/// Through the program: the flags, the exit status, and the listing of the output.
#[test]
fn the_program_attaches_and_lists_it_back() {
    let dir = support::scratch_dir::ScratchDir::new("pdf-transform-writer-cli");
    std::fs::write(dir.join("report.csv"), "a,b\n1,2\n").expect("written");
    let source = committed("PDF20_AN001-BPC.pdf");
    let output = Command::new(env!("CARGO_BIN_EXE_quorra-transform"))
        .args([
            "attachments",
            source.to_str().expect("utf-8"),
            "--attach",
            "report.csv",
            "--name",
            "q3.csv",
            "--description",
            "third quarter",
            "-o",
            "out.pdf",
        ])
        .current_dir(&dir)
        .output()
        .expect("runs");
    assert_eq!(
        output.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );

    let listing = Command::new(env!("CARGO_BIN_EXE_quorra-transform"))
        .args(["attachments", "out.pdf", "--list"])
        .current_dir(&dir)
        .output()
        .expect("runs");
    assert_eq!(listing.status.code(), Some(0));
    assert_eq!(
        String::from_utf8_lossy(&listing.stdout),
        "q3.csv\tq3.csv\t8\t-\n"
    );

    // Attaching it a second time under the same name is exit 2: the file defeated the request.
    let again = Command::new(env!("CARGO_BIN_EXE_quorra-transform"))
        .args([
            "attachments",
            "out.pdf",
            "--attach",
            "report.csv",
            "--name",
            "q3.csv",
            "-o",
            "out2.pdf",
        ])
        .current_dir(&dir)
        .output()
        .expect("runs");
    assert_eq!(again.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&again.stderr).contains("already named \"q3.csv\""));
}
