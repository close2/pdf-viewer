//! `tools/bands.sh` writes a machine's bands in the rows its own directory states.
//!
//! Not a conformance question, and it lives here for `bounded.rs`'s reason: this is the crate whose
//! gates read the repository's own tools.
//!
//! # What it guards
//!
//! A retake renders each machine file from a template directory's rows and keys, and a key the
//! template states as `none` stays `none` (`tools/bands.py`'s `render`). The template was the first
//! machine directory in the listing, so a retake on the RX 580 under Vulkan would have written its
//! `turn_ahead_ms` and `turn_back_ms` as the software adapter's `none` and dropped the bands ADR 4246
//! took. A machine that has a directory is its own template (ADR 4255); one that has none takes the
//! directory stating the fewest `none`, so it is asked for every figure some machine has a band for.

#![expect(
    clippy::expect_used,
    reason = "test code: a gate that cannot read the repository's own machine files has not found \
              a defect, and reporting that as one would be worse than stopping"
)]

use std::path::{Path, PathBuf};
use std::process::Command;

fn repository_root() -> &'static Path {
    // `CARGO_MANIFEST_DIR` is `<root>/tools/conformance`, so two levels up is the root. This
    // cannot fail for a crate that is in the workspace, which is the only way this test runs.
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(Path::parent)
        .expect("the manifest directory of a workspace member has two ancestors")
}

fn machines() -> PathBuf {
    repository_root().join("doc/checks/machines")
}

/// The directory `tools/bands.sh template` names for a fingerprint.
fn template_for(fingerprint: &str) -> PathBuf {
    let output = Command::new("bash")
        .arg(repository_root().join("tools/bands.sh"))
        .args(["template", fingerprint])
        .output()
        .expect("bash runs");
    assert!(
        output.status.success(),
        "tools/bands.sh template failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    PathBuf::from(String::from_utf8_lossy(&output.stdout).trim())
}

fn nones(directory: &Path) -> usize {
    std::fs::read_dir(directory)
        .expect("a machine directory reads")
        .filter_map(Result::ok)
        .filter(|entry| entry.path().extension().is_some_and(|e| e == "toml"))
        .map(|entry| {
            std::fs::read_to_string(entry.path())
                .expect("a machine file reads")
                .lines()
                .filter(|line| line.trim_end().ends_with("= none"))
                .count()
        })
        .sum()
}

#[test]
fn every_machine_with_a_directory_is_its_own_template() {
    let mut seen = 0;
    for entry in std::fs::read_dir(machines()).expect("the machines directory reads") {
        let directory = entry.expect("an entry reads").path();
        let Ok(fingerprint) = std::fs::read_to_string(directory.join("fingerprint")) else {
            continue;
        };
        seen += 1;
        let template = template_for(fingerprint.trim());
        assert_eq!(
            template.canonicalize().expect("the template exists"),
            directory.canonicalize().expect("the directory exists"),
            "a retake for {} would take its rows from another machine",
            directory.display()
        );
    }
    assert!(
        seen >= 2,
        "fewer than two machine directories: nothing was compared"
    );
}

#[test]
fn a_machine_without_a_directory_takes_the_one_stating_the_fewest_nones() {
    let template = template_for("processor=none; processors=0; device=nothing");
    let fewest = std::fs::read_dir(machines())
        .expect("the machines directory reads")
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| path.join("fingerprint").is_file())
        .map(|path| nones(&path))
        .min()
        .expect("at least one machine directory");
    assert_eq!(
        nones(&template),
        fewest,
        "{} states more `none` than another machine directory",
        template.display()
    );
}
