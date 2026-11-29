# 2362 — A rebuild steps over stream data, and position weighs an object stream's copy

An audit round on review 2326 (`doc/reviews/2326-reader-audit.md`), findings F01, F03, F04, F05
and F08, in `pdf-viewer-audit`. Each finding has a hand-built file in
`crates/pdf-syntax/tests/reader_review_2326.rs`, and a copy in `crates/pdf-syntax/tests/hostile/` seeds
the `document` fuzz target.

- **F01 (ADR 4015).** `xref::scan` skips a candidate header that starts inside the data of a
  stream it accepted. The extent comes from a confirmed direct `/Length`, then an indirect one
  resolved from the other candidates, then the first `endstream`. A stream with no `endstream`
  skips nothing. `find_trailer_by_scan` skips a `trailer` inside the same extents. An attachment
  that reuses its host's numbers no longer replaces the host's catalog and pages.
- **F03 (ADR 4017).** A section whose trailer does not read now cuts the chain, and the older
  numbers go to their own headers (ADR 2526). The search for a missing `trailer` keyword stops at
  the next `startxref`, so it no longer takes the next update's trailer and reads a cycle.
- **F04, F05 (ADR 4016).** `object_stream_object` uses the object at a stream's offset only where
  its header names that stream. Otherwise it searches by header (`XREF_OFFSET_SEARCHED`). It refuses
  a `/Type` other than `ObjStm`. A member of a stream that cannot be opened logs the new class
  `syntax/object-stream-unreadable`, which `pdf-archive` maps to the base standard.
- **F08 (ADR 4018, which supersedes ADR 0395's rule).** In a rebuild or a cut chain, the copy
  further into the file wins between an ordinary copy and a compressed one (§7.5.6). §7.5.7's
  reuse of a freed number is that order.
- **Failing first.** Run before any fix, with only the new repair class added, all five new
  tests failed.
- **Ledger.** 7.3.8.1, 7.5.5, 7.5.6 and 7.5.7 gain the tests. The two 7.5.7 note sentences that
  stated the old rules are rewritten, and every row stays `implemented`.
- **Left.** F09, F10, F12, F15 (G2), F02, F14 (G3), F06, F07 (G5), F11 (G6), F13 (G7).
  `damaged_dictionaries` still reads headers inside stream data.

**Gates.** Over pdf-syntax, pdf-model, pdf-transform, pdf-archive and conformance: fmt 0; clippy
`-D warnings --all-targets` 0; sandbox build 0; nextest `--lib --bins --tests` 6133 run, one failure,
`names::every_rust_path_a_doc_comment_names_is_one_this_tree_declares` on `pdf-font`'s
`File::open`, which main fails too; rustdoc `-D warnings --document-private-items` 0 for pdf-syntax
and pdf-archive; `cargo test -p conformance` the same one failure; fuzz `cargo check --bins` 0;
`tools/fuzz.sh document -- -runs=50000` from the nine `hostile/` seeds 0, no crash;
`tools/state.sh launch` 0, 6 documents, 37 figures banded, 0 outside.
