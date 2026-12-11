# 2802 — A `.notdef` a shown code selects is a glyph referenced, and a kept clip no `AF` names owes no media type

2026-12-11, `pdf-viewer-lane5`, `round-2802`, the validator lane. Round 2798's left item 1 and round 2796's left
item 1; ADRs 6621 and 6622; ADRs 6623 to 6628 and Q2303 unused.

- **`.notdef` and the second exemption** (ADR 6621). ISO 19005-2 section 6.2.11.8 calls showing `.notdef` a
  reference to that glyph, the word section 6.2.11.7.2's second exemption asks about, and the name is in neither
  list: a font that references it is not exempt. The brief's premise held, and was half the story: the Type 3
  branch counted the name, the Type 1 branch passed it over, and both comments said it was passed over. §9.6.5.3
  and its note make a Type 3 `.notdef` a glyph drawn under that name; the Type 1 pass-over contradicted section
  6.2.11.8's wording. **Ours was wrong for Type 1**: `unlisted_glyph_name` asks `.notdef` in both branches, and
  both comments say so. `a_shown_code_that_selects_notdef_rules_the_exemption_out` failed before, on a Type 1 font
  whose `/Differences` names code 66 `.notdef`.
- **veraPDF 1.30.3 and this tree on planted files** (ADR 6621 says how each is built). The Type 3 file fails
  6.2.11.8 alone at 2b, 6.2.10.9 at 4, and 6.2.11.7.2 with 6.2.11.8 at 2u, in both; the Type 1 file gains
  `fonts/to-unicode-present` at 2u, where veraPDF fails 6.2.11.7.2 — the one row of eight judgements that moved;
  the controls conform in both. veraPDF's extra 6.2.10.7-1 at 4 judges a U+0000 it derives for `.notdef` in a file
  holding no map, which is not the clause's. **The census**, `--stage claims` then `report` over a copy of round
  2798's work: its table equals that round's line for line once the plant's path is read alike, so no verdict
  moved, and both disagreement columns are empty.
- **A kept clip's media type** (ADR 6622). Part 4's section 6.9 and Annex A.2 name no media type (the printed text
  agrees with `doc/pdfa/`), nor does part 2's section 6.8; the base standard asks one of an embedded file stream
  *used as an associated file* (Table 44, §14.13.2). The QuickTime output's clip is filed in the tree and no `AF`
  names it: ours stands, and veraPDF's 6.9-1, which holds every embedded file stream to §14.13.2's sentence, is
  wrong on the printed texts. No converter item is owed; pdf-issues #385's dated revision is the reopening trigger.
- Ledger: §9.6.5.2, §9.6.5.3 and §14.13.2 `implemented` before and after, not edited. No owner audit file edited.

**Gates.** `final.sh`: the template's stages over `pdf-font`, `pdf-archive`, `pdf-archive-convert`, `pdf-model` and
the seven crates that call the validators or the converter (round 2798's set; no public type changed, so no fuzz
stage), then `pdf-model`'s three gates and both archive corpora behind the lock. Stamps equal; fmt, clippy, bins,
the Windows lint, nextest, rustdoc, corpus, raster_golden, drawn_while_read, the validator corpus and
`archive_corpus` 0; nextest 8045 of 8045, failed 0 and expected 0 against `expected-failures-current.json`;
raster_golden held 974, moved 0; the validator corpus missed 0 and over 0 at every target; `archive_corpus` 8 of 8.
Conformance 100, 538 of 540: its two failures were this record's placeholder and a scratch path it and ADR 6621
named. Both were rewritten after the run, and conformance was rerun alone on them: 540 of 540.

**Left, in order.** (1) A Type 1 code its program's own `/Encoding` array leaves at `.notdef` reaches no name through
`selected_glyph_name`, so it does not rule the exemption out though it draws `.notdef` (ADR 6621): the name table's
reading of the Type 1 array, `pdf-font`'s. (2) The owner's answer to Q2291. (3) Parts 1 and 3 are claimed and not
judged. (4) When part 4's dated revision is published, `embedded-files/associated-file-media-type`'s population.
