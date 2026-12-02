//! `xfa-form` names no PDF type: it depends on no `pdf-*` crate, and `pdf-model` depends on it.
//!
//! Not a conformance question of ISO 32000-2; it lives here for `worker_features.rs`'s reason —
//! this is the crate whose gates read the repository's own manifests.
//!
//! # What it guards
//!
//! The owner's `doc/questions/A1607` builds XFA 3.3's data binding and layout in a crate of its own
//! with no PDF types in it, so that another viewer could take the layout without this program's PDF
//! reader, and ADR 4277 records it. A crate's boundary is decided by its dependency graph and
//! nothing else, and the day a convenience brings `pdf-syntax`'s `RepairClass` back into the
//! template's reading, the boundary is gone without a compiler saying so. So the graph is read:
//! `xfa-form`'s normal dependencies, followed to the bottom, hold no `pdf-*` package and no package
//! of this workspace that holds one, and `pdf-model` reaches `xfa-form` — the direction the owner
//! named, "`pdf-model` depends on the layout crate and never the other way".

#![expect(
    clippy::expect_used,
    clippy::print_stdout,
    reason = "test code: a gate that cannot run cargo has not found a defect, and the gate prints \
              the population it judged, which is what makes its verdict readable"
)]

use std::path::Path;
use std::process::Command;

/// The crate the boundary is drawn around.
const CRATE: &str = "xfa-form";

/// The repository root, two levels above this crate's manifest.
fn repository_root() -> &'static Path {
    // `CARGO_MANIFEST_DIR` is `<root>/tools/conformance`; a workspace member always has two
    // ancestors, which is the only way this test runs.
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(Path::parent)
        .expect("the manifest directory of a workspace member has two ancestors")
}

/// The package names of `package`'s normal-dependency graph, itself first, one per line.
fn normal_graph(package: &str) -> Vec<String> {
    // `--color never`: the lines are parsed, and CI sets `CARGO_TERM_COLOR=always` (ADR 1879
    // section 5). `--prefix none` and `{p}` leave one package and its version on each line.
    let output = Command::new(env!("CARGO"))
        .current_dir(repository_root())
        .args([
            "tree", "--locked", "--color", "never", "-e", "normal", "--prefix", "none", "-f",
            "{p}", "-p", package,
        ])
        .output()
        .expect("cargo runs");
    assert!(
        output.status.success(),
        "cargo tree -p {package} failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8_lossy(&output.stdout)
        .lines()
        .filter_map(|line| line.split_whitespace().next())
        .map(str::to_owned)
        .collect()
}

#[test]
fn the_xfa_crate_depends_on_no_pdf_crate() {
    let graph = normal_graph(CRATE);
    println!(
        "{CRATE}'s normal dependencies: {:?}",
        graph.get(1..).unwrap_or_default()
    );
    let pdf: Vec<&String> = graph
        .iter()
        .filter(|name| name.starts_with("pdf-"))
        .collect();
    assert_eq!(
        pdf,
        Vec::<&String>::new(),
        "{CRATE} depends on a PDF crate, and A1607 gives it no PDF type (ADR 4277)"
    );
}

#[test]
fn pdf_model_depends_on_the_xfa_crate() {
    let graph = normal_graph("pdf-model");
    assert!(
        graph.iter().any(|name| name == CRATE),
        "pdf-model no longer reaches {CRATE}: the XFA packets would be read twice, or by PDF code"
    );
}
