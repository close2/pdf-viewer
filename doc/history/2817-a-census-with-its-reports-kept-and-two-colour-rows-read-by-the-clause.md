# 2817 — A census with its reports kept, and two colour rows read by the clause

2026-12-12, `pdf-viewer-lane4`, branch `round-2817` (`main` after 2815), the PDF/A converter lane.
ADRs 6741, 6742 and 6743; ADRs 6744 to 6748 and Q2318 unused.

- **The census** (ADR 6743). Round 2756's patched cross-check, every report kept outside the
  tree, converted both corpora at 2b and 4 against 2756's reports. One source written then is
  refused now: veraPDF's `6-1-12-t01-pass-a` at 2b, on `signatures/signatures-use-signature-fields`.
  Its signature widget is named only by a page's `/Annots`, and the catalog states no `AcroForm`.
  §12.7.3 makes it no field, so the row is right, and ADR 6437's "agreement" was wrong (ADR 6742).
  The comment is corrected and a unit test added. One source changed its rows: Isartor
  `6-3-4-t01-fail-f` adds `font-programs-embedded`. Its symbolic ZapfDingbats with no `/Encoding`
  would reach `four` in the shipped CFF face's Standard built-in encoding (§9.6.5.2), so ADR 6685's
  refusal is correct. Reproduced on a one-page file, which a non-symbolic `/Flags` writes.
- **The separations row.** It stops the same eight veraPDF fixtures and no real file. It is
  **refused** by default, with ADR 1188's `supply` as the route. Two arrays differing only by a
  filter and by indirection are **carried** at both parts. veraPDF 1.30.3 fails that output and
  passes two identical arrays; the clause sets both differences aside, so it governs (ADR 6743).
  New tests: the 2b refusal, and the carry at 2b and 4.
- **The DeviceCMYK row** (ADR 6741). It stops the same seven real files at part 4, all on overprint
  mode 1. With `--authorise overprint-mode` four are written and conform, two stay refused for a
  state no rewrite reaches, and two stop on other rows. The default stays refused, and the
  refusal now names the loss and the flag, or says the rewrite is not possible. New test: no
  profile refuses naming the flag, and the loss alone writes. Two standing tests now tell the two
  sentences apart, as `doc/pdf-a-mitigations.md` does; veraPDF passes all four authorised outputs.
- Stage 3 of the PDF/A walk (on `supplied_cmyk.rs`) was re-read whole and stamped; nothing in it
  changes. **Ledger:** no row moved. No owner audit file edited.

**Gates.** `final.sh` over `-p pdf-archive -p pdf-archive-convert -p pdf-transform -p
quorra-transform -p viewer-ffi -p viewer-host`, with fuzz, the gates worker, `archive_corpus`, the
validator's `corpus`, the pack tests and the invoice with its veraPDF. One run on the final source,
both stamps equal: fmt 0, clippy 0, bins 0, windows 0, nextest 0, doc 0, fuzz 0, bins_gates 0,
archive_corpus 0, archive_validator_corpus 0, pack 0, invoice 0, invoice_report 0, invoice_verapdf
0; nextest's failures equal `expected-failures-current.json`'s (none). Conformance was 100, two of
540, both this record's (a scratch path, the Gates paragraph unwritten); rerun on the finished
record, conformance 0 (540 of 540).

**Left, in order.** (1) A symbolic standard-14 face whose shipped program has no encoding of its
own: state the window's names as its `/Encoding` (ADR 6743). (2) The reachable overprint case as
an `unauthorised` decision rather than an outright refusal (ADR 6741).
