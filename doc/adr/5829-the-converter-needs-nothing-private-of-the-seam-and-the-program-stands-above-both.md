# 5829 — The converter needs nothing private of the seam, and the program stands above both

Session 2703. Status: **accepted**. Context: ADR 5725 (the split, in five steps; this carries its
third and fourth); ADR 5781 (the second); ADR 4123 (the build stamp a confined greeting carries);
ADRs 2140, 2141 (the transform suite's process split).

## Context

ADR 5725's third step asks that every path the converter takes from the seam's crate be public
with its documentation, or move to the side that owns it, so that the fifth step — `src/archive/`
becoming a crate of its own — is a move and not a redesign. Its premise names a `grep`, and a
`grep` cannot see a field read or a method called on a seam type, which is most of what visibility
decides. Counted both ways:

- **the premise's grep**, `grep -rn 'crate::' crates/pdf-transform/src/archive | grep -v
  'crate::archive'`, with each `use crate::{…}` list read item by item: 51 paths that leave
  `src/archive/`, over 23 seam modules and root items;
- **the compiler**: `src/archive/` copied into a scratch crate depending on `pdf-transform`,
  `crate::archive::` read `crate::` and every other `crate::` read `pdf_transform::`, then
  `cargo check --lib --tests`. It refused with 39 errors over two modules and fifteen items
  (`page_tree`, `information`; `optimize::catalog_of`, `MAX_WALK_DEPTH`,
  `refuse_a_document_only_recovery_reads`, `copy_closure`; `split::INHERITABLE`, `inherited`,
  `inherited_from`; `redact::widened_decode`; `update::TABLE_349`; `Report::settled`;
  `Carried::place`; three `page_tree` fields and `kids_at`).

ADR 5725's fourth step lifts `quorra-transform` and `quorra-transform-worker` out of the library,
because they reach every verb the seam dispatches and the conversion that is leaving it.

## Decision

1. **The fifteen are made `pub`, the two modules with them**, each already documented: they are the
   seam's readings of §7.7.3.2's page tree, §14.3.3's Table 349, Table 31's inheritable entries,
   §8.9.5.2's widened `/Decode`, the Info dictionary's carry, and a written output's settlement, and
   a copy in the converter would be a second reading of the same clause (principle 5). One is not
   the seam's at all: `copy_closure` is `pdf_syntax::serialize`'s, which `optimize` re-exported, so
   the converter names it where it is defined. After it the scratch crate compiles, library and
   tests, with no error.
2. **The binaries are the crate `quorra-transform`**, above `pdf-transform` and (after step 5)
   the converter: `src/bin/` moved whole, by `git mv`. The tests that start the program follow it,
   because `CARGO_BIN_EXE_` names only a package's own binaries: `verbs.rs`, `gate.rs`,
   `confined.rs` and `panics.rs` whole, and the program's runs out of `profiles.rs`, `writer.rs`,
   `archive.rs`, `archive/or_else_to.rs`, `archive/configured_press.rs` and
   `archive/recovered.rs`. The fixtures both sides build from are one file each beside the
   library's tests, included by path from the program's, in `tests/support`'s shape — never copied.
3. **The build stamp keeps covering both ends of the pipe.** The wire is still
   `pdf_transform::confined`'s, and so is the `IDENTITY` the worker greets with and `viewer-host`
   starts it under; but the broker and the worker now live in the crate above. A stamp over
   `pdf-transform/src` alone would let a worker built from an older program greet a newer one —
   the stale binary ADR 4123 exists to catch — so `build_stamp.rs` gains `emit_with`, which adds a
   named sibling's `src`, and `pdf-transform`'s build script names `quorra-transform`. A crate that
   names no sibling gets the stamp it had, byte for byte. The worker's Windows delay-load moved
   with the worker to `quorra-transform/build.rs`.

## Consequences

`pdf-transform`'s public surface gains the fifteen and two modules, and loses the dependency on
`inherited-descriptors`, which only the worker's first statement used. The library's build script
reads a sibling directory: a reading of files, not a dependency edge, and the one place the
library knows the program's name besides its own `WORKER_PROGRAM` constant. The commands that
named `-p pdf-transform` for the gate, the confined suite or the binary — `tools/state.sh`,
`tools/batch.sh`, `doc/todo/02`, the CI workflow's Windows line, the worker-program list, the
`inherited-descriptors` caller list, `viewer-ffi`'s C test and the two "build it with" messages —
name `-p quorra-transform`. Shown byte for byte by the comparison round 2697 ran (the record names
it and the count).
