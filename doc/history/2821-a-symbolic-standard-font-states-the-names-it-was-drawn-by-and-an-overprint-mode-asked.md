# 2821 — A symbolic standard font states the names it was drawn by, and an overprint mode asked

2026-12-12, `pdf-viewer-lane4`, branch `round-2821` (`main` after 2817), the PDF/A converter lane.
ADRs 6773 and 6774; ADRs 6775 to 6780 and Q2322 unused.

- **The encoding** (ADR 6773). A `Type1` dictionary stating no `/Encoding`, embedded with a shipped
  CFF face that has no encoding of its own, failed ADR 6685's read-back. Symbol and ZapfDingbats
  are drawn by Annex D's tables, but §9.6.5.2 hands a reader the face's standard one. The font now
  states `/Differences` naming the glyph the window drew each shown code from, and no unshown code.
  It is written only if the same read-back then holds, so where it does not the refusal stands. New
  tests: ZapfDingbats with six check-box marks and Symbol with Greek and `radical`, at 2b and 4,
  read back code by code and held by our validator; the report says `shown-names-stated`. veraPDF
  1.30.3 passes round 2817's one-page reproduction and its Symbol twin at both parts. **Census:**
  one source reached the route, Isartor `6-3-4-t01-fail-f`. Its font row is now decided at both
  targets. It stays refused on `annotations/normal-appearance-shape`, so no source is newly kept.
- **The overprint decision** (ADR 6774). Where every governing state can be written 0 and no page
  is photographed, the part 4 `DeviceCMYK` row is `Unauthorised` (`overprint-mode`, plus
  `press-assumed` for an assumed press). The report gives `--authorise overprint-mode`. A state no
  rewrite reaches, and a page to photograph, keep the refusal; part 2 keeps ADR 4065's fallback.
  Re-run over round 2817's census sources: six real files move from refused to unauthorised. Under
  the flag four are written, the same four, and two stop on other rows. Two stay refused for the
  state. Two standing tests now assert the decision, and a new one covers the assumed press.
- Stages 2 and 3 of the PDF/A walk were re-read whole, gained a sentence each, and were stamped.
  Stage 5 and the whole walk were re-read and stamped unchanged. `doc/pdf-a-mitigations.md` gained
  one entry and had one rewritten. **Ledger:** no row moved (§9.6.5.2 stays `implemented`). No owner
  audit file edited.

**Gates.** `final.sh` over `-p pdf-archive -p pdf-archive-convert -p pdf-transform -p
quorra-transform -p viewer-ffi -p viewer-host`, with fuzz, the gates worker, `archive_corpus`, the
validator's `corpus`, the pack tests and the invoice with its veraPDF. One run on the final source,
both stamps equal: fmt 0, clippy 0, bins 0, windows 0, nextest 0 (3017 of 3017), doc 0, fuzz 0,
bins_gates 0, archive_corpus 0, archive_validator_corpus 0, pack 0, invoice 0, invoice_report 0,
invoice_verapdf 0; nextest's failures equal `expected-failures-current.json`'s (none). Conformance
was 100, one of 540, this record's unwritten Gates paragraph; rerun on the finished record,
conformance 0 (540 of 540).

**Left, in order.** (1) Isartor `6-3-4-t01-fail-f`'s button widget whose normal appearance is one
stream. (2) Part 2's `DeviceCMYK` row, where the `ICCBased` default under an unauthorised
`overprint-mode` gives way to the `DeviceN` fallback: whether that row should name both flags.
