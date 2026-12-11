# 6621 — A `.notdef` a shown code selects is a glyph referenced, in Type 1 and Type 3 alike

Session 2802. Status: **accepted**, built in `crates/pdf-font/src/shown.rs` (`unlisted_glyph_name`), which
`crates/pdf-archive/src/table/fonts.rs` (`references_an_unlisted_glyph_name`, `to_unicode_maps_every_shown_code`)
and `pdf_model::pdfua` read. Context: ADR 6590, whose round left this; ADRs 1942 and 4887. Clauses: ISO 19005-2
sections 6.2.11.7.2 and 6.2.11.8; ISO 19005-4 sections 6.2.10.7 and 6.2.10.9; ISO 32000-2 §9.6.4, §9.6.5.2 and
§9.6.5.3; ISO 14289-1 sections 7.21.7 and 7.21.8.

## The question

`unlisted_glyph_name` decides section 6.2.11.7.2's second exemption, which excuses a Type 1 or Type 3 font its
`ToUnicode` map where the names of the glyphs it references are all in the Adobe Glyph List or among the Symbol
font's named characters (paraphrased). Its Type 3 branch counted a code whose `/Differences` names `.notdef` as
an unlisted name; its Type 1 branch passed `.notdef` over; its comment and `references_an_unlisted_glyph_name`'s
said both pass it over. Two readings of one sentence, and a comment matching neither code path.

## Reading

Section 6.2.11.8 forbids a text-showing operator, in any rendering mode, to reference the `.notdef` glyph
(paraphrased): the part's own word for showing `.notdef` is *reference*, the word the exemption asks about. A
`.notdef` a shown code selects is therefore among the glyphs referenced, and its name is in neither list (the
Adobe Glyph List has no row for it, and Annex D prints none). The font is not exempt.

- **Type 3 leaves no other reading open.** §9.6.5.3: "A Type 3 font's mapping from character codes to glyph names
  shall be entirely defined by its Encoding entry, which is required for Type 3 fonts." Its note denies Type 3
  fonts a default glyph name, so nothing substitutes: the `/CharProcs` glyph named `.notdef` is one the producer
  drew under that name (§9.6.4), which is ADR 1942's reading for section 6.2.11.8 already.
- **Type 1 reads the same.** The pass-over's comment called `.notdef` §9.6.5.2's substitute "rather than a glyph
  the content referenced", and said reporting it under both sections would state one fault twice. The first half
  contradicts section 6.2.11.8, which calls the same act a reference, and §9.6.5.2 makes it "an actual glyph named
  .notdef" of every program; the second is no reading of either clause, since each requirement is judged as
  written and such a file breaks both. **Ours was wrong for Type 1, and the comments for both.**
- Part 4's section 6.2.10.7 states the requirement with `should`; this tree's row is part 2's (`only_two`), so no
  part 4 answer can move.

## Decision

`unlisted_glyph_name` asks every name a shown code selects, `.notdef` included, in both branches, and both
comments say so. Test `a_shown_code_that_selects_notdef_rules_the_exemption_out` (`pdf-font`), failing before on
the Type 1 font whose `/Differences` names code 66 `.notdef`; it also pins the Type 3 case and two controls.

## Evidence, and one veraPDF rule this tree does not follow

Planted files, each one page under an sRGB output intent claiming the part it is judged at: a Type 3 font,
`/Differences [65 /A /.notdef]`, `(AB)` shown, no `ToUnicode`; the same with `/B` (the control); veraPDF's corpus
file `6-2-11-8-t01-fail-a`, whose Type 1 font was given `/Differences [0 /.notdef]` and lost its `ToUnicode`. veraPDF 1.30.3 and this tree: at 2b both fail section
6.2.11.8 alone; at 2u both fail 6.2.11.7.2 and 6.2.11.8 on the Type 3 file, and on the Type 1 file veraPDF fails
6.2.11.7.2 where this tree did not before and does now; the controls conform in both at 2u and 4. At 4 both fail
6.2.10.9 and veraPDF also fails its 6.2.10.7-1, whose test is
`toUnicode == null || (toUnicode.indexOf("\u0000") == -1 && toUnicode.indexOf("￾") == -1 && toUnicode.indexOf("﻿") == -1)`:
veraPDF derives U+0000 for `.notdef` and judges it as though a map stated it. Part 4's last sentence of section
6.2.10.7 binds the values a `ToUnicode` map states, where one is present (paraphrased), and this file holds none,
so that failure is not the clause's; this tree's map-values row reads only a map the file holds. veraPDF's 2u
answer comes the same way, through its rule 6.2.11.7.2-2 rather than -1: agreement at the clause, not at the test.

## Left

A Type 1 code its program's own `/Encoding` array leaves at `.notdef` reaches no name through
`LoadedFont::selected_glyph_name` (the table ADR 2956 describes gives it no glyph of its own), so it does not rule
the exemption out, though it draws `.notdef` and section 6.2.11.8's row reports it. Whether that table should name
the slot `.notdef` is `pdf-font`'s reading of the Type 1 array, for the round that owns the name table.
