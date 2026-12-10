//! A superlative scoped to a population that grows — the tightest pair this group has measured, the
//! largest fall this list has had — is true when written and made false by a row added later, and
//! nothing points back at the sentence from that row (ADR 0882, ADR 1427). `tools/superlatives.py`
//! lists every such sentence in the corpus gates' doc comments, `raster_golden`'s notes and the
//! ledger's notes; a sentence read and kept is in its `READ` list with the reason it stays.
//!
//! This file holds the unread at zero, the way `ledger_notes.rs` holds the notes' session ordinals
//! (ADR 6229): a new superlative over a growing population is rewritten as what is, deferred to the
//! command that ranks, or read and entered in `READ` — and a `READ` entry whose sentence has gone
//! fails as stale, so the list says only what was read. The script's `--self-test` runs its rules
//! over planted sentences first, so a clean answer is one the rules were shown able to break
//! (trap 13).

#![expect(
    clippy::expect_used,
    reason = "test code: a gate that cannot run `python3` over its own tools directory has not \
              found a defect, and reporting that as one would be worse than stopping"
)]

use std::path::Path;
use std::process::{Command, Output};

fn repository_root() -> &'static Path {
    // `CARGO_MANIFEST_DIR` is `<root>/tools/conformance`, so two levels up is the root. This
    // cannot fail for a crate that is in the workspace, which is the only way this test runs.
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(Path::parent)
        .expect("the manifest directory of a workspace member has two ancestors")
}

fn superlatives(flag: &str) -> Output {
    Command::new("python3")
        .args(["-I", "-B"])
        .arg(repository_root().join("tools/superlatives.py"))
        .arg(flag)
        .current_dir(repository_root())
        .env("PYTHONDONTWRITEBYTECODE", "1")
        .output()
        .expect("python3 runs tools/superlatives.py")
}

#[test]
fn the_rules_answer_every_planted_sentence() {
    let output = superlatives("--self-test");
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        output.status.success() && stdout.contains("every case holds"),
        "tools/superlatives.py --self-test failed ({}):\n{stdout}\n{stderr}",
        output.status
    );
}

#[test]
fn no_superlative_over_a_growing_population_is_unread() {
    let output = superlatives("--gate");
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        output.status.success(),
        "a superlative over a growing population is unread, or a READ entry is stale: rewrite the \
         sentence as what is (a comparison with a named member, or the command that ranks), or \
         read it and enter it in tools/superlatives.py's READ with its reason (ADR 6229):\n\
         {stdout}\n{stderr}"
    );
}
