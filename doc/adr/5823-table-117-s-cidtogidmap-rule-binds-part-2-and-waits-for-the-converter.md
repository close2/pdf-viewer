# 5823 — Table 117's CIDToGIDMap rule binds part 2, and its row waits for the converter's answer

Session 2702. Status: **accepted**.
Context: ISO 32000-1:2008 9.7.4.1 Table 117 and 9.7.4.2; ISO 32000-2 §9.7.4.1 Table 115 and
§9.7.4.2; ISO 19005-2 sections 6.2.11.2 and 6.2.11.3.2; ISO 19005-4 sections 6.2.10.2 and
6.2.10.3.2; ADR 3446 (`fonts/cidfonttype0-glyphs-selected-by-cid`); ADR 5775 (the sieve's reading
that named this as wider ground).

## Context

ADR 5775's reading of `fonts/cidfonttype0-glyphs-selected-by-cid` noted that ISO 32000-1:2008's
Table 117 keeps `/CIDToGIDMap` to Type 2 CIDFonts, a wider ground than that row judges. The round
was asked whether part 2 needs a row of its own.

## The reading

- **ISO 32000-1:2008, Table 117** marks the entry optional and for Type 2 CIDFonts only, and its
  last sentence says the entry may appear only in a Type 2 CIDFont whose TrueType program is
  embedded. **9.7.4.2** repeats it for the other case: a Type 2 CIDFont whose program is referenced
  by name shall not contain the entry.
- **ISO 32000-2, Table 115** makes the entry required for a Type 2 CIDFont with an embedded program
  and drops the "only"; its **§9.7.4.2** has the processor ignore the entry where the program is not
  embedded. ISO 32000-2 states no prohibition.
- **ISO 19005-2 section 6.2.11.2** holds every font to ISO 32000-1:2008's 9.6 and 9.7; section
  6.2.11.3.2 restates only the requiredness half. ISO 19005-4 section 6.2.10.2 holds fonts to
  ISO 32000-2, which has no such rule.

So **part 2 needs a row and part 4 does not**: `fonts/cid-to-gid-map-only-on-embedded-type2`,
`Clauses::only_two("6.2.11.2")`, failing every `CIDFontType0` that states the entry (any value) and
every Type 2 CIDFont without a program that states it. ADR 3446's row stays: it is ISO 32000-2's
glyph-selection argument, which binds both parts, for the name-keyed CFF with a map stream.

## Decision

1. **The row is written and tested**, and kept out of the tree until it can land (the predicate in
   `table/fonts.rs` next to ADR 3446's, the part-2 6.2.11.2 sentence in `coverage.rs`, and the test
   `a_cid_to_gid_map_fails_outside_an_embedded_type2_cid_font`, which passed with the crate's 454).
2. **It does not land alone.** With the row in place, `cargo nextest run -p pdf-transform --test
   archive` failed four tests: the unconsidered-requirements ratchet, and three conversions at 2b
   that the converter now refuses (`cid_keyed_by_map`, `type1_under_cid_font`, `cut_program`). In
   `cid_keyed_by_map` the rewrite the converter already runs (ADR 3446) drops the map, so the
   source fails the new row and the output would not; the other two were not read. The decision table has no answer for the row, so `decide` refuses with
   its catch-all. Answering it belongs to the decision table (lane 4, which is moving the
   converter's core in ADR 5725), and a validator change that turns three passing conversions into
   refusals is not one to merge ahead of that answer.
3. **The row lands with the converter's answer, in one change**: the patch, a Remedy for the row in
   `archive/decision/fonts.rs` (the map's removal, which ADR 3446's rewrite already performs for its fonts), and the three tests unchanged.

## Consequences

Until then a PDF/A-2 output may hold a `CIDFontType0` with a `/CIDToGIDMap`, which ISO 32000-1:2008
forbids. The cross-check of this round (ADR 5821) ran its conversions and its judge with the row in
place: none of the 10 170 outputs fails it, and no conversion's last diagnostic names it, so the
two corpora reach the rule only through the three hand-built fixtures above (trap 8: that is a
sentence about these corpora, not about the files that exist).
