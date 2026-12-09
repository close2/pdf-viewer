# 2672 — A history entry added moves the file identifier

2026-12-09, `pdf-viewer-lane5` on branch `round-2672` (8e683ef13, `main`). The PDF/A validator lane.

- **The premise did not hold.** `cargo run --release -p pdf-archive --example frontier` prints no
  subclause without a sentence-level reading (176 read, 572 sentences), and the veraPDF corpus
  (`--test corpus -- --ignored`) reads `missed` 0 and `over` 0 on all six targets. Neither instrument
  had a next subclause to give, so the round took the verdict's `Check::Unchecked` rows (24) and
  closed the one whose blocker this tree had already removed.
- **ISO 19005-2 section 6.6.5, ISO 19005-4 section 6.7.4** (`metadata/file-identifier-changes-with-history`):
  `Unchecked` → `Implemented`. ADR 0929's blocker, an object resolved as of an earlier revision,
  was `xref::walk_revisions` and `Document::as_of`, both crate-private and used by
  `Document::version`. `pdf_syntax::Document::each_revision` (new `revision.rs`) is their public
  face; the check compares each pair of revisions with a catalog: a history entry added (multiset)
  with the second `ID` string unchanged fails. A021 pertains to 6.6.6 only, so part 2 binds. ADR 5581.
- **Tests**: two fixtures in `table/metadata.rs` (added and kept fails at 2b and 4, moved passes;
  unchanged passes; replaced fails; first packet added fails; one revision passes), each failing
  with the comparison inverted; one in `revision.rs` (two revisions, oldest first, own trailers).
- **Corpus after**: unmoved, as expected: no witness sits under 6.6.5 or 6.7.4.
- **Converter census**: the row arrives as unconsidered, so `archive_unconsidered.txt` names it,
  which its test allows; the answer is the archive lane's (ADR 5581 item 5).
  `doc/pdfa-remedies.md` no longer lists it as unchecked.
- **Review 2341**: A01 to A05 are fixed on this tree per lane 6's inventory; A06 (Implemented rows no
  test names) is open, and lane 6's.
- **Ledger**: §7.5.6 stays `implemented`; no row changed.

**Gates.** One run of the round's gate script over `-p pdf-syntax -p pdf-archive -p pdf-transform`
on the final source: `cargo fmt --all --check` 0; `clippy --all-targets -D warnings` 0; `cargo build
-p pdf-sandbox --bins` 0; nextest `--lib --bins --tests` 0 (2583 passed, 0 failed; no failure in
`expected-failures-current.json` for these crates, none fixed); rustdoc `-D warnings
--document-private-items` 0; `cargo nextest run -p conformance --no-fail-fast` 0. The corpus
(`--test corpus -- --ignored`) before and after: `missed` 0, `over` 0 on all six targets.

**Left, in order.** (1) The converter's answer for the row in `archive/decision/metadata.rs`, then
strike it from the census. (2) Review 2341 A06. (3) The 23 remaining `Unchecked` rows each wait on a
text this project does not hold or on a `pdf-model`/`pdf-signature` reader (DER strictness).
