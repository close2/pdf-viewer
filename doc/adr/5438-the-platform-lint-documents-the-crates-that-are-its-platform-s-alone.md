# 5438 — The platform lint documents the crates that are its platform's alone

Session 2654. Status: **accepted and built** (`tools/platform-check.sh`). ADRs 4537, 5285, 5310;
record 2648.

## Context

`windows-sandbox` and `print-windows` compile to empty crates on Linux: every item is under
`cfg(windows)`. The rounds' rustdoc (`-D warnings --document-private-items`) and the merge's
`state.sh docs` run on Linux, so neither has ever read their comments. Record 2648 found eleven
public functions in `windows-sandbox/src/windows.rs` whose comment opened "[`created`]'s safe
face" and the like — an intra-doc link from a public item to the private `unsafe` function it
wraps. `cargo doc --target x86_64-pc-windows-gnu` refuses all eleven under `-D warnings`
(`rustdoc::private_intra_doc_links`); nothing in the tree ran it.

## Decision

1. **The eleven name their private function in code quotes, not as a link.** The sentence still
   says which `unsafe` call the safe face wraps; a reader of the private documentation finds it
   one item below. A link the public documentation cannot resolve is worse than none.
2. **`tools/platform-check.sh --lint` on a Windows target documents `print-windows` and
   `windows-sandbox`** after its Clippy, with `-D warnings` added to `RUSTDOCFLAGS` (or its
   encoded form) as the script already adds it to `RUSTFLAGS`, twice: the public documentation,
   where a link to a private item fails, and `--document-private-items`, where a broken link in a
   private comment does. CI's `build (Windows)` and a round's gnu lint run that script, so both
   now hold it.
3. **Only the crates that are the target's alone.** Every other package the script names compiles
   on Linux too, and the Linux rustdoc holds its comments; the `cfg(windows)` parts of those crates
   are left to Clippy, as before. Documenting all of them would cost CI a rustdoc of the
   workspace's core for what the Linux one mostly reads already.
4. **macOS's `darwin-sandbox` is the same case and is taken with it**: documented for
   `aarch64-apple-darwin` here, public and private, it is clean, so CI's `build (macOS)` holds it
   from this round on.

## Consequences

A comment in a Windows-only or macOS-only crate now fails CI, and a Windows-only one a round's gnu
lint, where it fails rustdoc. `--lint` takes two small rustdoc runs longer; `check` mode is unchanged and
still `exec`s Cargo, which `tools/platform-check-audit.py`'s invocation test reads.
