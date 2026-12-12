# 2846 — A loss each document decides is stated after the decision that takes it

2026-12-12, `pdf-viewer-lane4`, branch `round-2846` (`main` after 2843), the PDF/A converter lane.
ADR 6973. ADRs 6974 to 6980 and Q2347 are unused.

- **The construction** (ADR 6973): the page is composed after the decisions it lists. Of ADR
  6949's two ways, working each row's loss out earlier would write each row's decision a second
  time beside the page; instead `prepared_after_the_stated_decisions` decides the stated
  per-document rows by the conversion's own chain (`decision_for`) over a first preparation, and
  where one takes a loss makes the preparations again with it known (`Provenance::decided`).
  `stated_requirements` lists such a row as it lists a row whose loss the table fixes: one path,
  the decision's loss. A row whose document takes no loss is not listed and owes nothing
  (`unstated`). The cost, a second preparation, falls only on a document taking such a loss under
  a profile stating it.
- **Config**: `append-statement` is admitted wherever `decision::conditional` names a loss
  (`stated_by_its_decision`; `statement_hands_on` for the `discard` after it), and
  `A_LOSS_DECIDED_PER_DOCUMENT` is gone. `NeedAppearances` goes the same way; no profile states it.
- **On the page under `state-every-loss`**, each read back from the written object: image
  alternates (part 4, `/Alternates` gone), both appearance rows (`/AP` written), both grey rows
  (a CMYK intent, no `/DefaultGray`), the widths row (`/Widths` stated), the stream filters (no
  `/XXXDecode`) and the base standard's repairs (the content decodes whole), the last three at 2b
  and 4. The part 2 CMYK row's loss comes with `overprint-mode`, which that profile does not grant,
  so it is refused before any page. **Under `no-data-loss`** none is named: its `stop` refuses each.
- Tests: three in `tests/archive/per_document_losses.rs` (the first failed on main: no statement);
  `config.rs`'s statement test counts every conditional row admitted. Profiles' comments, the
  mitigations, ADR 6949's status and the PDF/A walk's stages 2 and 3 name it; stages 1 to 5 and
  *The whole walk*, re-read whole, are restamped.

**Gates.** `final.sh` over round 2843's `-p` set, with fuzz, the gates worker, `archive_corpus`, the
validator's `corpus`, the pack tests, the invoice with its veraPDF, and the new test's eleven
outputs through veraPDF at their flavours (added). One run on the final source, both stamps equal:
fmt 0, clippy 0, bins 0, windows 0, nextest 0 (3052 of 3052), doc 0, fuzz 0, bins_gates 0,
archive_corpus 0, archive_validator_corpus 0, pack 0, invoice 0, invoice_report 0, invoice_verapdf
0, artifacts 0, art_verapdf 0 (11 of 11 PASS). nextest's failures equal
`expected-failures-current.json`'s: none. Conformance was 100, failing 1 of 540 on this paragraph,
then unwritten. Rerun on the finished record: conformance 0.

**Ledger:** no row moved. No owner audit file edited. **Left, in order.** (1) Q2332's answers.
(2) A structure destination standing alone. (3) The part 2 CMYK row's loss under a profile granting
`overprint-mode` with it.
