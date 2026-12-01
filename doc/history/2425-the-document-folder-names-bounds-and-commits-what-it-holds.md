# 2425 — The document folder names, bounds and commits what it holds

Round 2425, in the worktree `pdf-viewer-lane5`, on main at `f233011e3`. It fixed review 2395's
F12, F13 and F16 to F19, the six Rust findings round 2403 left in `crates/pdf-vfs`; each was still
open at HEAD (round 2422's `wire.rs` change did not reach them). Each fix has a test in
`crates/pdf-vfs/tests/a_commit.rs`; with the sources at HEAD and the test kept, five failed (F12,
F13, F16's count, F17, F19) and F18's and the insertion test could not compile, the fields they
name being new. F16's ceiling-before-names test passes at HEAD too: it is a cost, not an answer.
ADRs 4135 to 4138.

- **F12** (ADR 4135): a plain name is claimed by a name the document spells exactly before one
  replacement made, then by the document's name, then by place.
- **F19** (ADR 4136): every `flush` commits, and a later one with bytes written since replaces
  what its handle filed — one commit of two sections, the copy detached and the whole file
  attached, the second computed by a worker of its own; insertion twice is refused by name,
  `VfsError::InsertedAlready`. libfuse's `fuse.h` is the argument: no flush can be told final.
- **F13, F17** (ADR 4137): `Committed::unserved` reports a write that landed and a generation
  that was not then read; `Backing::snapshot` reads key and bytes from one open.
- **F16, F18** (ADR 4138): `MAX_PAGES` bounds the worker's count where it is read; a per-page
  directory compares with `max_entries` first; `Config::max_staged_total` bounds every write in
  flight together (`VfsError::InFlightFull`, `EFBIG`), and `flush` moves the bytes rather than
  copying them.
- RFC 0003 sections 4 and 5.4 now say what ADRs 4135 and 4136 decided.

Left, in the review's order: F06's crash leftover, F07's group, ACLs and extended attributes,
F08, F09 and F15 (the KIO face's C++), F14; F17's in-place rewrite under a served generation;
two files the document names identically are still told apart by place.

**Gates.** Over `-p pdf-vfs -p pdf-vfs-ffi -p pdf-fuse -p pdf-transform`: fmt 0, clippy
`-D warnings --all-targets` 0, `cargo build -p pdf-sandbox --bins` 0, nextest `--lib --bins
--tests` under `xvfb-run -a` 0 (1727 passed, 32 skipped, nothing against
`expected-failures-current.json`); rustdoc `-D warnings --document-private-items` for `pdf-vfs`
0; `cd fuzz && cargo check --bins` 0; `cargo test -p conformance` 0 once two citations of
§7.9.6.2 became §7.9.6.
