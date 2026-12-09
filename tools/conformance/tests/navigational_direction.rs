//! `doc/state-of-play.md` says what the program does, and never what the owner wants next.
//!
//! The owner's direction changes by an answer in `doc/questions/A*` and by the brief a round is
//! given; a sentence in a navigational document that names it goes stale the day the next answer
//! is given, and the first reader it misleads is the round that reads the capability list first
//! (review 2365, finding B01: a paragraph called the 2026-10-14 code-improvement word the current
//! target thirteen days after A681 replaced it). CLAUDE.md's "Where knowledge lives" writes the
//! four navigational documents as *what is*; this holds the one sentence shape that broke it.
//!
//! What is read is the file's opening, above its `## The state of play` heading, where a reader
//! is told what the file is and where to go; `doc/HANDOVER.md`'s row that quotes the
//! code-improvement word as the description of one *kind* of round is a description, not a
//! direction, and is not read.

#![expect(
    clippy::expect_used,
    reason = "test code: a gate that cannot read its own repository has not found a defect, and \
              reporting that as one would be worse than stopping"
)]

use std::path::Path;

/// Phrases that state the owner's direction rather than what the program does.
const DIRECTION: [&str; 3] = ["current target", "until I say otherwise", "currently asks"];

#[test]
fn state_of_play_states_no_direction() {
    // `CARGO_MANIFEST_DIR` is `<root>/tools/conformance`; a workspace member always has two
    // ancestors, which is the only way this test runs.
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(Path::parent)
        .expect("the manifest directory of a workspace member has two ancestors");
    let text = std::fs::read_to_string(root.join("doc/state-of-play.md"))
        .expect("doc/state-of-play.md is committed");
    let opening = text
        .split("\n## The state of play")
        .next()
        .expect("split yields at least one piece");
    let stated: Vec<(usize, &str)> = opening
        .lines()
        .enumerate()
        .filter(|(_, line)| DIRECTION.iter().any(|phrase| line.contains(phrase)))
        .map(|(index, line)| (index.saturating_add(1), line))
        .collect();
    assert!(
        stated.is_empty(),
        "doc/state-of-play.md's opening states the owner's direction, which the newest A file \
         and the brief carry instead: {stated:?}"
    );
}
