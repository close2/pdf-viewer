# 2809 — A code that names `.notdef` is held to its width, and the `crls` member left outside Annex B.1

2026-12-11, `pdf-viewer-lane5`, `round-2809`, the validator lane. A2291's owed item, round 2805's left item 1, and
Q2310; ADRs 6677 and 6678; ADRs 6679 to 6684 unused.

- **A2291** (ADR 6677). The `Unchecked` row `signatures/revocation-information-held-in-the-crls-member` is withdrawn
  and Annex B.1's revocation sentence is carried by `signatures/revocation-information-is-a-signed-attribute` alone:
  the annex points back to 12.8.3.3.1's signed attribute, so a CRL in `SignedData.crls` is outside it. The row was
  named in `table/interaction.rs` (the row, and the attribute row's comment) and `coverage.rs` only; no test,
  `unjudged` list, converter list or ledger note named it. **A departure from the brief**: it asked for Annex B.1 and
  both base clauses quoted verbatim; ISO 19005 and ISO 32000-1 are paraphrased here, never quoted (ADR 0187,
  `doc/third-party-data.md`), so the ADR paraphrases Annex B.1 and quotes ISO 32000-2's §12.8.3.3.1/.2, which keep
  the base text.
- **The width of a code that names `.notdef`** (ADR 6678). Part 2's section 6.2.11.5 names no glyph it leaves out,
  part 4's binds every glyph referenced for rendering, and Table 109 requires `/Widths` to agree with the program.
  `LoadedFont::named_notdef` answers a Type 1 program's own `.notdef` where the encoding selects it by name (the
  fill, or `/Differences`), and `program_advance` falls back to it; a `.notdef` substituted for a missing name stays
  declined. Layout is untouched (`metrics::program_widths`). Test first:
  `a_code_that_selects_notdef_by_name_is_held_to_its_width` failed on the fill's width, then passed; the row test
  `a_code_that_names_notdef_is_held_to_notdefs_width` was written after the fix.
- **veraPDF 1.30.3 beside, on round 2805's planted pair**: the fail file now fails 6.2.11.5 at 2b and 6.2.10.5 at 4
  in both validators; the control fails neither. The older disagreements ADR 6645 lists are unchanged.
- **Q2310**: the ten unchecked rows that wait on a text, each text's price and terms read from its publisher's page.
  Free: RFC 2315; Adobe's Type 1 book, #5015, #5176 and #5177 (CC BY-ND 4.0 on the page); ICC.1:2010-12 (identical to
  ISO 15076-1:2010, per color.org) and ICC.1:2003-09, on request. Not confirmed free: ISO/IEC 14496-22. Paid: ISO
  16684-1 whole, 16684-2, 14533-3. Asks which to fetch, whether two stand-ins may stand, and whether to buy.
- Ledger: §9.6.2.1 `implemented`, `loading/program.rs` and the new test added; §9.6.5.2, §12.8.3.3.1 and §12.8.3.3.2
  `implemented`, not edited. No owner audit file edited. `how-a-glyph-reaches-the-screen.md`'s Stage 4 and whole
  walk re-read: both still true (`program_advance` is not read by layout); stamped, not corrected.

**Gates.** `final.sh`: the template's stages over round 2805's `-p` set (pdf-font, pdf-archive, the converter,
pdf-model and seven callers; no fuzz stage), then pdf-model's three gates and both archive corpora behind the lock.
Stamps equal; fmt, clippy, bins, the Windows lint, nextest, rustdoc, corpus, raster_golden, drawn_while_read, the
validator corpus and `archive_corpus` 0; nextest 8072 of 8072, failed 0 and expected 0 against
`expected-failures-current.json`; raster_golden held 974, moved 0; `archive_corpus` 8 of 8. Conformance 100, 539 of
540: this record's placeholder. The paragraph was written after the run, and conformance was rerun alone on the
final record: 540 of 540.

**Left, in order.** (1) The owner's answer to Q2310, then the work it orders. (2) A bare CFF's unencoded code, on
#5176. (3) When part 4's dated revision is published, `embedded-files/associated-file-media-type`'s population.
