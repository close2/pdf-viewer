# 6597 — A font row's answer is made whatever another row refuses

Session 2799. Status: **accepted**. Context: ADR 2520 (its third bound, "no copy for a refused
file", withdrawn here), ADR 2543 (the `.notdef` rows joining the restatement), ADR 6574 (Annex A.2's
row read source by source, and a held clip named). Clauses: ISO 19005-4 sections 6.2.10.4.1,
6.2.10.6, 6.2.10.9 and Annex A.2; ISO 19005-2 section 6.2.11.6.
Code: `crates/pdf-archive-convert/src/prepare.rs` (the TrueType restatement in `Prepared::of`),
`crates/pdf-archive-convert/src/decision.rs`. Tests, in the `archive` suite:
`truetype_cmap::a_font_rows_answer_does_not_wait_on_another_rows_refusal`,
`truetype_cmap::a_font_rows_answer_is_the_same_at_the_three_flavours` and
`truetype_cmap::a_kept_clip_converts_a_restated_font_at_four_f`.

## Context

`225188.pdf` converts at 4 and 4e and was refused at 4f on four rows: Annex A.2's (it embeds no
file) and three font rows, sections 6.2.10.4.1 and 6.2.10.9 (answered at 4 by giving a code that
reached `.notdef` a glyph of its own) and section 6.2.10.6 (answered at 4 by restating the program's
`cmap`). Those three clauses bind every conforming file of the part and say nothing of a flavour;
Annex A.2 asks a 4f file for its EmbeddedFiles key and nothing of its fonts; the validator fails the
same three rows at all three flavours. The difference was the converter's. ADR 2520's third bound
skipped the restatement wherever another failed row was one the table refuses by name, because then
"the document is refused whatever its fonts say", and reported the skipped rows `NotBuiltYet` for a
construction that is built. Two things were wrong beyond the verdict moving with the flavour:

- **The table's lookup is not the decision.** `answers_nothing` asked whether the table answers a
  row, and an operator can answer a row the table refuses: `keep-media = "attach"` answers Annex A.2's
  with the clip a Screen annotation played (`Decision::Configured`, ADR 6574). A part 4 page
  showing a TrueType font whose `cmap` is restated, and holding such a clip, was refused at 4f by
  its font row and nothing else. The test failed first so.
- **The report misstated why.** A count of what stops a conversion read three rows that stop
  nothing: ADR 6574's ranking found 17 of the 28 refusals at 4f made by Annex A.2's row alone, and
  `225188.pdf` was outside those 17 for this reason.

## Decision

The restatement is made for its rows whatever another row decides. The skip, its sentence and
`answers_nothing` are removed. A row's answer is its own clause read against the file, so a refusal
elsewhere neither withholds that answer nor stands in for it. The copies stay inside ADR 2520's
first two bounds, the 32 places the checker keeps and 32 MiB of copied program. Those bounds
already held for a file that converts, so a refused file now costs at most what a converted one does.

## Consequences

- Round 2791's 29 part 4 sources at 4, 4e and 4f, 87 conversions on this build and round 2796's:
  one line moves. `225188.pdf` at 4f is now refused by Annex A.2's row alone, with its three font
  rows `stated` as at 4 and 4e. The other 86 keep their exit statuses and refused rows.
- Cost on `225188.pdf` at 4f, dev build, three warm runs each at a load average near 50: before,
  0.14 to 0.15 s and about 24 MiB peak resident; after, 0.12 to 0.13 s and about 25 MiB. The
  difference in memory is the copied program, and the difference in time is within the noise.
- The kept clip's page now converts at 4f. Our validator and veraPDF both pass its output at 4f.
- The part 2 test that held the skip now holds the opposite. The same four fonts are `Stated` with
  and without a composite font that `fonts/cmap-embedded-or-predefined` refuses, and the file with
  that font is still refused.
