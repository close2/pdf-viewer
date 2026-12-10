# 5901 — The converter stands in a crate of its own, moved and not changed

Session 2712. Status: **accepted**.
Context: ADR 5725 (the converter becomes `pdf-archive-convert`, step 5 planned in session 2703);
ADR 5829 (steps 3 and 4: the seam's shared readings public, the binaries in `quorra-transform`);
`CLAUDE.md` principle 4 (each crate with one stated responsibility).

## Context

ADR 5725's first four steps left `pdf-transform` naming its `archive` module only in `lib.rs`'s
`pub mod archive;`. Step 5 is the move: `src/archive/` becomes `crates/pdf-archive-convert/src/`,
with its tests, as a move proved by the multiset of moved lines and by the program's output before
and after. Two kinds of test did not move whole, and ADR 5725 left them to be split by test.

## Decision

1. **The source moves with one rewrite and five lines of `lib.rs`.** `crate::archive::X` reads
   `crate::X`, `pub(in crate::archive)` reads `pub(crate)`, every other `crate::` reads
   `pdf_transform::`, and an `include_bytes!`/`include_str!` path loses one `../`. `lib.rs` gains
   `#![forbid(unsafe_code)]` and `#![warn(missing_docs)]`, its first line names the crate, and one
   sentence names `pdf-transform`'s writers rather than "every other writer in this crate".
   Nothing else changes: the moved lines' multiset, the rewrite applied to the old side, differs
   from the new by those five lines alone, and the moved tests' by none.
2. **A test that runs every verb keeps the seam's verbs and gives the conversion a test of its
   own.** `encrypted_sources.rs` and `pdf_ua_claim.rs` loop over every verb, the conversion among
   them. The seam's half stays in `pdf-transform`; the conversion's half is a new test file of the
   same name in `pdf-archive-convert`. Their fixtures — §7.6's encrypted sources, the PDF/UA
   documents, the gate's judgement and the corpus walk — are one module each under
   `pdf-transform/tests/<name>/shared.rs`, included by `#[path]` from both, the pattern
   `tests/archive/recovered/shared.rs` already follows for `quorra-transform`. The four
   `an_archive_…` tests of `pdf_ua_claim.rs` move whole.
3. **The owner's audit files are moved or re-pathed and not otherwise edited.**
   `archive_external_components_spec_audit.rs` moves with one `use` re-pathed;
   `annexes_d_f_i_spec_audit.rs` stays beside the annexes it audits with its four
   `pdf_transform::archive` paths read `pdf_archive_convert`, which `pdf-transform` takes as a
   dev-dependency for it and `pdf-archive` for `tests/merge.rs`. A dev-dependency on a crate above
   is a test's reach, not the library's: the library names neither.
4. **`pdf-transform` drops `skrifa`**, which only the converter read, and keeps `pdf-font`, which
   redaction reads (`redact.rs`, `redact/text.rs`: the composite `CMap` and the vertical
   displacements). `pdf-archive` becomes a dev-dependency: the seam's source names it only in
   comments.

## Consequences

The converter's gates are `-p pdf-archive-convert`'s: `--test archive`, `--test archive_corpus`,
`--test profiles`, the two pack jobs' `--lib` and `--test archive` lines, and a second PDF/UA
corpus walk beside the seam's in `tools/state.sh writer`. A clause's code path in the ledger names
`crates/pdf-archive-convert/src/` where it named `crates/pdf-transform/src/archive/`.
