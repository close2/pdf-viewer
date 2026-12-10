# 2758 — The conversions the file defeated, each named by its cause

Lane 4, the PDF/A converter, in `pdf-viewer-lane4` on branch `round-2758` (`main` after 2756).
No `pdf-syntax` or `pdf-model` site is touched. The report's shape is `pdf-transform`'s.

**The defeated conversions (ADR 6269).** Round 2756's status-2 conversions are sixteen sources at
all six targets, rerun here with `--report=json`. Every one stops in
`Document::open_with_password`, before the converter reads anything:
- §7.6.4.1, a user password: ten (iBooks Author, OpenOffice, `encryption_openpassword`, PDFBox's
  `PasswordSample-*` and `sign_me_protected`);
- §7.6.5.1, encrypted to recipients: four (PDFBox's `AES*ExposedMeta`, `AESkeylength*`);
- §7.5.2, no header: `jhove-errors/PDF-HUL-137`, a macOS AppleDouble resource fork;
- §7.5.4, no cross-reference and no object: `minimal_test.pdf`, `%PDF-1.4` then `%%EOF`.

**Defects: none.** No panic, no budget, and no output the converter wrote and could not read back.
**Repairs handed on: none.** No source holds damaged structure for a repair to recover.

**Named refusals.** The status stays 2 (RFC 0002 §4.4, ADR 0852 §4): the file stopped the run, not
this program. The cause used to appear only on standard error. `Report::failure_to_json` now
writes `error.unopened`, which is `{source, because}` or `null`. `pdf_transform::Unopened` names
eight causes, and `Refusal::unopened` maps `pdf-syntax`'s error onto them. RFC 0002 §4.5 says so.

**Fixture.** `quorra-transform/tests/verbs.rs::a_source_that_does_not_open_is_named_by_its_cause`
covers the four causes, each on its source reduced: the AppleDouble's first bytes,
`minimal_test.pdf` whole, the committed `stream-recipients.pdf`, and `pdf.js`'s `issue21579.pdf`
(skipped without the submodule). It fails without the change, because no `unopened` field existed.

**The walk.** Stages *The whole walk*, 1, 2 and 5 were re-read whole and stamped. Stage 2 now
states the route a source that does not open takes, and Stage 5 states its report.

**Ledger:** no row touched (7.5.2, 7.5.4, 7.6.4.1, 7.6.5.1 stay `implemented`).

**Gates.** `final.sh` over `-p pdf-archive-convert -p pdf-transform -p quorra-transform -p
conformance`: fmt 0, clippy 0, windows 0, bins 0, archive_corpus 0, doc 0, fuzz 0. nextest 100 and
conformance 100 failed three tests on this record and one comment. Fixed, then reran: conformance 0.

**Left, in order.** (1) Q2257's answer. (2) ADR 6253's authorise-only classes A2229 and A448.
(3) A later ranking reads `error.unopened.because` instead of standard error.
