# 2810 — A same-kind face read back as written, and a field beside a machine face

2026-12-11, `pdf-viewer-lane4`, branch `round-2810` (`main` after 2806), the PDF/A converter lane.
ADRs 6685 and 6686; ADRs 6687 to 6692 and Q2311 unused.

- **2380-V05, premise held as an unproved claim; no written output differed** (ADR 6685). A face Table
  124 admits under the file's own subtype was proved for advances alone. The review's first test and
  96 probes (`TrueType` and `Type1`, `/Flags` 0, 4, 32, 36, every named encoding, none, odd
  `/Differences` names) draw every code 32 to 255 as the window drew it, on main and here. One case
  differs inside the conversion: a non-symbolic `TrueType` font with no `/Encoding` reaches 0o361
  through the face's (1, 0) subtable where the window drew `ae`, and `truetype_cmap` restates it back.
- **The change.** The unrestated route reads the font back as written: a shipped face by `proved`,
  an operator's by its selection. A `TrueType` divergence is owed to the restated `cmap` and refused
  by `owed_routes_restated` where that is not prepared; any other refuses at once. Refusing every
  divergence turned two `truetype_cmap` tests red, which is how that case was found. The stale
  entries were read one by one: `/Widths` and `/FirstChar`–`/LastChar` stay the producer's and the
  program is restated to them; the descriptor's metrics are the producer's statements, and A48 forbids
  inventing over them.
- **A field's value beside a machine face, premise held** (ADR 6686). A plain field never gets one;
  a rich-text field's span in an invented face that falls short does (this host's Noto Sans CJK).
  Planted: a pack-subset `Times-Roman` showing beta on the page, the field showing ą in it and 中 in a
  Helvetica span. The test failed first (the second conversion gave ą `.notdef`). In a constructed
  stream the survey now reads a direct font dictionary, the construction's own, as no font
  (`WrittenBy::Construction`), and `constructed_ahead` keeps every stream naming a document font.
- **Tests.** `same_kind_substitute` (4 guards), the gate's unit test, and
  `a_glyph_a_field_shows_beside_a_machine_face_is_kept_in_the_subset_the_pages_ask_for` (pack,
  `#[ignore]`d without it). veraPDF passes all ten outputs at 2b and 4.
- **The teaching walk.** Stages 2, 3, 5 and the whole walk re-read whole and stamped: stage 2's survey
  condition and stage 3's read-back and free-text sentence corrected; stage 5 and the whole walk stand.
- **Ledger:** no row moved (§9.6.5.2, §9.6.5.4, §12.7.4.3 `implemented`). No owner audit file edited:
  `annex_q_audit_tests.rs` builds a `Walk`, so the flag lives in `State`.

**Gates.** `final.sh` over pdf-archive, pdf-archive-convert and its reverse dependencies, one run on
the final source (both stamps `c2727b700f10b5bd`): fmt, clippy, bins, the Windows lint, rustdoc, the
gates worker, `archive_corpus` (8 of 8), the validator's corpus, the pack tests (8 of 8) and the
invoice's three stages all 0; nextest 2999 of 2999, failed 0 and expected 0; conformance 539 of 540,
the one failure this paragraph's placeholder, so conformance alone is rerun on this record.

**Left, in order.** (1) The review's `remaining` `map_err(|_| ..)` sites (round 2806). (2) Q2300's answer.
