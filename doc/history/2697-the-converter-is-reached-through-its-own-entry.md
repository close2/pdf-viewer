# 2697 — The converter is reached through its own entry

2026-12-10, `pdf-viewer-lane4` on branch `round-2697` (2a27f9ca6, `main` after round 2690).

**ADR 5725's step 2, done (ADR 5781).** `Plan::Archive` and `Report::archive` are gone from the seam.
`pdf_transform::open_and_consult` is the first half of every verb — the sources opened and the policy asked
once through `consult` — and both `run_plan` and the converter's new entry, `archive::convert`, call it.
`convert` returns `archive::Converted`, the seam's `Report` beside the `Conversion` (no longer optional: an
`Ok` conversion always has one). `ArchivePlan::OPERATION` is Table 22's bit 11, the reading `Plan::operation`
gave the variant. The JSON keeps its `archive` key through `Report::to_json_beside`, `null` from every other
verb. The binary holds a `Job` (`Seam(Plan)` or `Archive(ArchivePlan)`) and a `Done`; `viewer-host`'s
archiving calls `convert`; the converter's tests read `report.report.refused` where they read `report.refused`.
`run_pass` returns its `Conversion` instead of writing it into the report, which removed `derived.rs`'s
unreachable "was not converted" branch. `apply_protected`'s archive test could no longer be written against the
library (the entry takes no protection), so it holds the refusal where it can still be asked: the command line.

**Byte for byte.** The binary built from 2a27f9ca6 and from this tree, run over 356 commands — 40 veraPDF
files per target (all of each smaller directory, a seeded sample of the larger), with and without
`--report=json`, five `--or-else-to` runs per target, and the usage refusals `archive` owns — compared stdout,
stderr, exit status and every output file: 356 the same (252 exit 0, 98 exit 4, 5 exit 1, 1 exit 3). The
conversion's clock was normalised on every channel: its `D:` and ISO 8601 dates, and §14.4's second `/ID`
string, which hashes the dated bytes — the base binary differs from *itself* across a second without it.

**`archive/languages.rs`** (round 2688's item): the walk now reads RFC 3066
(`pdf_model::structure::rfc_3066_language_tag`), the grammar of ISO 32000-1:2008, 14.9.2 that ISO 19005-2
section 6.7.4 names (ADR 5709). The two rows it answers bind part 2 alone, so no target branch was needed. A
test failed first: `en-a`, a tag RFC 3066 admits and BCP 47 refuses, was respelled to the empty identifier in
a catalog and named in a property list. `config.rs`'s `language` supply stays BCP 47, the narrower grammar.

**Gates.** `final.sh` over `pdf-transform`, `viewer-host`, `viewer-ffi`, `viewer-core`: fmt 0, clippy 0,
`platform-check --lint x86_64-pc-windows-gnu` 0, bins 0, nextest 0 (3196 run, 3196 passed), `archive_corpus
-- --ignored` 0 (8 passed), fuzz 0 (`Plan` changed), conformance 0, stamps equal. Rustdoc 101: one intra-doc
link to the removed `archive::run` in `prepare.rs`; with it pointed at `convert`, rustdoc alone is 0.
`audit-diff.py`: failed 0, expected 0; the manifest is unchanged. Conformance ran again after this paragraph.

**Left, in order.** ADR 5725's step 3, the shared readings made public — a first count, not the premise's grep:
`grep -rhoE 'crate::[a-z_]+(::[A-Za-z_][A-Za-z0-9_]*)*' crates/pdf-transform/src/archive | grep -v
'^crate::archive' | sort -u` is 38 paths and misses `use crate::{…}` lists; step 4, the binaries into a
`quorra-transform` crate; step 5, the move. The audit queue's A02 entry is the orchestrator's to move.
