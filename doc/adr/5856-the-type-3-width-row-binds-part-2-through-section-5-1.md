# 5856 — The Type 3 width row binds part 2 through section 5.1

Session 2706. Status: **accepted**.
Context: ISO 19005-2 sections 5.1 and 6.2.11.5; ISO 19005-4 section 6.2.10.5; ISO 32000-1 9.6.5
Table 113 and 9.9; veraPDF rule 6.2.11.5-1 on `6-3-6-t01-fail-a` (a Type 3 font's `/Widths [0 0]`
against procedures stating `1000` and `800`).

## The reading

- Part 2's section 6.2.11.5 is about an embedded font program, which ISO 32000-1 9.9 makes a
  `FontFile` stream; a Type 3 font has none, so **veraPDF files this under the wrong clause**.
- Part 2's section 5.1 holds a conforming file to every requirement of ISO 32000-1, and that
  edition's Table 113 requires the `d0` and `d1` horizontal displacement to be consistent with the
  font's `/Widths` entry. So the file does not conform, and **ours was wrong** to pass it: the row
  `fonts/type3-glyph-procedures-state-their-width` cited part 4 alone.
- ISO 32000-1 does not define "consistent"; the row keeps part 2's own measure from section
  6.2.11.5, a thousandth of a unit, the only one either part states.

## Decision

The row cites `Clauses::both("5.1", "6.2.10.5")`; part 2's section 5.1 reading names it.

## Consequences

- Test: `the_type3_width_row_binds_both_parts`, failing before.
- For lane 4: the remedy keyed on this row (`pdf-transform/src/archive/type3_widths.rs`, ADRs 2847,
  2907) is not part-gated, so it now meets part 2 files too; its tests at 2b are the converter's to
  run.
- **Read against the converter (ADR 5887).** A Type 3 font whose `/Widths` (500) disagree with
  its procedures' `d0` (750) is **refused** at 2b and at 4 by default
  (`fonts/type3-glyph-procedures-state-their-width`); under `--authorise type3-width-as-drawn`
  the output passes ours and veraPDF at both. The part 2 consequence is met; nothing for lane 4.
