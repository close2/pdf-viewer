# 5927 — A comb's count of drawn characters is a prefix sum

Session 2715. Status: **accepted** and **built**. Context: ISO 32000-2 §12.7.5.3 Table 231 bit 25;
review 2496 finding B15, gathered by review 2498's R08; ADR 0225 (the hit is the caret's inverse).
Code: `crates/pdf-model/src/variable_text.rs` (`comb`).
Test: `pdf-model` `forms_suite`
`hostile_forms::a_hit_at_the_end_of_a_long_comb_costs_what_a_hit_at_its_start_does`.

## Decision

The drawn characters before each boundary among the displayed codes are counted once, as a prefix sum
beside them. The caret, every selection run and the glyph cells read it, and a pointer's hit goes
back from a cell to a boundary by bisecting it, since it never decreases. The hit recounted from the
start for every candidate boundary: at `/MaxLen` 16 384 the right edge cost 407 ms on `main` against
the left edge's 59 ms, and the two cost the same here. The test asserts the right edge is within three
times the left edge and 20 ms, a ratio rather than a figure because the layout before both is the
machine's.
