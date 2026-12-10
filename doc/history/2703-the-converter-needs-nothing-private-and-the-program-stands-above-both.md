# 2703 — The converter needs nothing private, and the program stands above both

2026-12-10, `pdf-viewer-lane4` on branch `round-2703` (e57eab32c, `main` after round 2697).

**ADR 5725's step 3, done (ADR 5829), counted twice.** The premise's grep, with `use crate::{…}` lists
expanded, finds 51 `crate::` paths leaving `src/archive/`; a grep cannot see a field or a method, so the
compiler counted too: `src/archive/` copied into a scratch workspace member, `crate::archive::` read `crate::`
and every other `crate::` read `pdf_transform::`, `cargo check --lib --tests`. It refused 39 times over two
modules (`page_tree`, `information`) and fifteen items; all were made `pub`, already documented, except
`copy_closure`, which is `pdf_syntax::serialize`'s and is now named there. Then the scratch crate compiled
clean, library and tests. Rustdoc asked for three `page_tree` items the newly public docs link to (`MAX_DEPTH`,
`MAX_NODES_VISITED`, `refuse_a_page_tree_no_reader_can_walk`). No behaviour changed.

**Step 4, done.** `quorra-transform` is a crate: `src/bin/` moved by `git mv`, with `verbs.rs`, `gate.rs`,
`confined.rs`, `panics.rs` and 21 tests out of `profiles.rs`, `writer.rs`, `archive.rs` and three of its
submodules — the ones that start the program, since `CARGO_BIN_EXE_` names only a package's own binaries.
The fixtures both sides build from are four shared files beside the library's tests, included by path, not
copied. The build stamp keeps covering both ends of the pipe: `build_stamp.rs` gained `emit_with`, and
`pdf-transform`'s build script names `quorra-transform`'s `src` (a stale worker is what ADR 4123 catches).
Followed: `tools/state.sh`, `tools/batch.sh`, `doc/todo/02`, the CI's Windows confined line, the worker
list, `inherited-descriptors`' caller list, `viewer-ffi`'s C test, the two "build it with" messages, and
`doc/crate-map.md` (a new row). `doc/PLAN.md` has no crate table — it defers to the crate map — so it is
unchanged. Workspace members are `crates/*`, so the new crate needed no entry.

**Byte for byte.** Base binaries built from e57eab32c, the round's from this tree, round 2697's
`compare.py` (the dates and the second `/ID` string normalised) over its 356 commands: 356 the same.

**Gates.** `final.sh` over `pdf-transform`, `quorra-transform`, `viewer-host`, `viewer-ffi`,
`inherited-descriptors`, `confined-transport`, with a stage added: clippy over the four other crates whose build
scripts include `build_stamp.rs`. fmt 0, clippy 0, stampers 0, `platform-check --lint x86_64-pc-windows-gnu` 0,
bins 0, nextest 0 (2429 run, 2429 passed), `archive_corpus -- --ignored` 0, fuzz 0 (`fuzz/Cargo.lock` lost
`pdf-transform`'s `inherited-descriptors`), stamps equal; doc 101 (the three private links above) and conformance
100 (this paragraph, and the platform audit's calibration, which removed `pdf-transform` and now removes
`quorra-transform`, the package shipping the binary). After both fixes, `final2.sh`: fmt 0, clippy 0, windows 0,
nextest of the two transform crates 0 (1671 passed), doc 0, fuzz 0, stamps equal. `audit-diff.py`: failed 0,
expected 0; the manifest is unchanged. Conformance ran again after this paragraph.

**Left, in order.** ADR 5725's step 5, the move, planned there: 135 source files, 81 test files and the other
converter tests, three examples, four callers, 195 ledger code paths, 20 documents. 2312-A02 names steps 1-4 done.
