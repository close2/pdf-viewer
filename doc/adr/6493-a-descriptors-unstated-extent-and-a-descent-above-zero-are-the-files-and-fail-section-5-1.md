# 6493 — A descriptor's unstated extent and a `/Descent` above zero are the file's, and fail section 5.1

Session 2786. Status: **accepted**. Context: CLAUDE.md principle 5; ADR 3477 (one channel, and
"every class breaches section 5.1" unless it is a bound of the reader's), ADR 3581 (an agreed
erratum is the standard), ADR 6445 (which left these two departures unclassed); trap 11. Code:
`crates/pdf-font/src/metrics.rs` (`vertical_extent`, `extent_required`),
`crates/pdf-font/src/repair.rs`, `crates/pdf-archive/src/repairs.rs`. Tests:
`metrics::measured_extent_tests::an_unstated_extent_and_a_descent_above_zero_are_logged`,
`metrics::measured_extent_tests::every_font_but_type_3_owes_the_extent`,
`descriptor_extent::a_descriptor_stating_its_extent_conforms_and_each_departure_fails_the_base_standard`
in `pdf-archive-convert`'s `archive` suite.

## The reading

ISO 32000-2 §9.8.1's Table 120 types both entries `number` and marks each "( Required, except for
Type 3 fonts )". `/Ascent`'s row defines "The maximum height above the baseline reached by glyphs
in this font", and `/Descent`'s "The maximum depth below the baseline reached by glyphs in this
font. The value shall be a negative number." Issue #190 (agreed, `doc/errata-read.md`) strikes
*negative* and writes the value as *a number less than or equal to zero*. ISO 32000-1's Table 122,
part 2's base, prints the same two rows. §9.8.2 is the flags' clause and states no sign: the brief's
"§9.8.2's sign" is Table 120's own sentence.

So each departure is the file's, and neither is a bound of this reader's that a conforming file
could reach:

- **An entry absent, or of another type than a number, in the descriptor of a font other than
  Type 3** fails the row's requirement. The reader reads the em box in its place: a repair.
- **A `/Descent` above zero** fails the value sentence in both editions. The reader reads it as the
  depth it states with the sign put back (`measured_extent`, ADR 0716): a repair.

Neither is "a repair the reader logs with no PDF/A row" (that is `descriptor-extent-implausible`,
whose band is the reader's), and neither is "no departure". Zero stays accepted: it is the
erratum's own floor. Whether part 2 should hold a zero `/Descent` to ISO 32000-1's printed
*negative* is a different question (no repair is made there) and is not decided here.

## Decision

- `font/descriptor-extent-unstated` (§9.8.1): logged by `vertical_extent` where `required` — every
  font but Type 3, `extent_required` — and `/Ascent` or `/Descent` is absent or no number, at the
  absent entry's site. `font/descent-positive` (§9.8.1): logged wherever `/Descent` is a number
  above zero, whether the band then accepts the pair or not, since the clause's condition is the
  sign alone. A number past `f32`'s range is read by the band and logged as implausible.
- Both map to section 5.1 alone (`base`): no row of ISO 19005 states a rule for a descriptor's
  extent.

## What the count said

ADR 6445 priced the first class at "79 of the 82 descriptors" of the converter's fixtures. A census
of the tree today finds 83 descriptors in `pdf-archive-convert`, 3 lacking `/Ascent` (one test
module, whose fixtures already fail section 5.1 on `/Flags`), and 36 in `pdf-archive`, 19 lacking
both (18 in `src/table/fonts.rs`); none states a positive `/Descent`. The figure did not hold.

## Consequences

- A file whose only departure is one of these fails section 5.1 in the validator. The converter
  answers both inside section 5.1's whole-file rewrite where the font states the value (ADR 6494),
  and its output check refuses, naming the class, where it does not.
- A Type 3 font's descriptor never reaches `vertical_extent` today (`LoadedFont::load` refuses the
  font first); `extent_required` keeps the exception exact if one does.
