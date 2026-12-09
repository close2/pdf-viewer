# 2676 — The validator's unbounded walks bounded, and every checked row named by a test

2026-12-09, `pdf-viewer-lane5` on branch `round-2676` (6af4f4559, `main`). The PDF/A validator lane.

- **2500-W09, premise held** (`equivalent` and `order_references` were depth-only). `/Order` is now
  read under one `pdf_syntax::Walk` in `Mode::Once`; `equivalent` is one `Comparison` per call that
  remembers the pairs of indirect objects it entered and decodes each stream once. Both are exact,
  not approximations: a set adds nothing twice, and a conjunction that met a pair again has either
  already failed or is on a cycle (ADR 5613). Four new bound classes, `archive/…`, are cuts on the
  document's channel and listed in `repairs::CUTS`; a cut `/Order` reports no group missing.
- **2500-W10, premise held** (one nested validation per specification). The verdict for one `/EF`
  stream is kept on the document by stream and nesting depth (`Document::derived`), so the row, its
  exemption pass, the converter's `embedded_file_fails` and the second validation judge it once.
  The suggested allowance on distinct embedded files is argued against in ADR 5614.
- **Tests failed first, by count, on plants**: `a_doubling_chain_is_compared_once_a_pair` (32 767
  pairs for 15), `an_order_array_naming_one_array_twice_is_read_once` (2^20 entries for 40),
  `one_embedded_stream_named_by_many_specifications_is_judged_once` (2 000 judgements for 1). Also
  `a_comparison_past_its_depth_is_cut_and_recorded`, `two_cycles_of_one_shape_are_the_same_object`,
  `an_order_past_its_depth_is_not_fully_read`.
- **2341-A06**: the census, re-run, found 14 of the 200 `Implemented` rows named by no test (the
  audit's 20, less six since tested). Each now has a pass/fail twin whose expected values come from
  its clause, so an inverted check fails it; the census reads 0. The rows: crypt-filter-is-identity,
  indirect-object-syntax, integer-values, real-values, string-lengths, character-identifiers,
  charset-lists-every-glyph-in-the-program (a hand-built Type 1 program, since the corpus is not in
  a checkout), the Separation-alternate and Indexed-base rows of both parts,
  a-device-dependent-page-carries-an-output-intent, and the two optional-content-or-view-action rows
  (the part-4 row's 4e exception asserted through `table::binding`).
- **Ledger**: no ISO 32000-2 clause's code changed; no row moved. No owner audit file edited.

**Gates.** `final.sh` over `-p pdf-archive`: fmt 0, clippy `-D warnings` 0, pdf-sandbox bins 0,
nextest 0 (442 passed, 3 skipped; `audit-diff.py`: failed 0, expected 0), rustdoc 0; conformance 0
after this paragraph was written (it was 100 for its absence, `records::every_record_since_the_rule_states_its_gates`).

**Habit.** The census script's first form (one `re.S` regex over each table file) ran past two
minutes; a line scan takes a second. Count rows by lines.

**Left, in order.** (1) The converter's own walks of review 2500 (W07, W08: lane 4's module).
(2) The other open validator findings of the queue.
