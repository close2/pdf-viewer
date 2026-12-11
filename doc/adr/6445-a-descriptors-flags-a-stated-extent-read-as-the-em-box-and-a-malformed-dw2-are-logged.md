# 6445 — A descriptor's `/Flags`, a stated extent read as the em box, and a malformed `/DW2` are logged

Session 2780. Status: **accepted**. Amended by ADR 6493, which classes the two departures left
unclassed below and finds their fixture count different. Context: CLAUDE.md principle 1; ADR 3477 (one channel), ADR 3574
(the census), ADR 6399 (`metrics.rs`'s four sites held as repairs); trap 5. Code:
`crates/pdf-font/src/metrics.rs` (`descriptor_flags`, `vertical_extent`, `Vertical::read`),
`crates/pdf-font/src/repair.rs`, `crates/pdf-archive/src/repairs.rs`,
`tools/conformance/tests/repair_census.rs`. Tests: `metrics::flag_tests::a_word_absent_or_out_of_range_is_logged`,
`metrics::measured_extent_tests::a_pair_read_as_the_em_box_is_logged`,
`metrics::vertical_default_tests::a_dw2_not_of_two_numbers_is_logged`.

## Context

ADR 6399 read `metrics.rs`'s sites when the census first saw them and held four as repairs, counted
until their classes were logged: `/Flags` absent or no unsigned 32-bit integer read as every flag
clear (two sites), a stated `/Ascent` and `/Descent` read as the em box, and a malformed `/DW2` read
as Table 115's default. Each test failed first with an empty log where its class was expected.

## Decision

- **`font/flags-unusable`** (§9.8.2): `descriptor_flags` logs it where the word is absent — Table
  120 lists `/Flags` as "(Required)" with no exception — or is not the "unsigned 32-bit integer"
  §9.8.2 states. It is placed at `site(descriptor, "Flags")`, the entry where it is indirect and
  otherwise the whole file: the reader is handed the descriptor's dictionary, not the reference that
  named it, and its public signature is shared with `pdf-model` and the converter. Mapped to section
  5.1 alone.
- **`font/descriptor-extent-implausible`** (§9.8.1): `vertical_extent` logs a stated pair
  `measured_extent` rejects. Mapped to **no row**: the band that rejects it is this reader's
  (`TOLERANCE` is the one number there the standard does not print), a measured face can fall
  outside it, and the extent sizes a selection highlight, placing no mark.
- **`font/dw2-malformed`** (§9.7.4.1, Table 115's "array of two numbers"): `Vertical::read` logs a
  present `/DW2` of any other shape, read as before — its first two elements where both are numbers,
  and otherwise the default. An absent `/DW2` is the table's own default and no repair. Mapped to
  section 5.1 alone.
- `HELD` loses `metrics.rs`'s line and `REVEALED` its name, so the census can hold it no more.

## Not classed here, and what that costs

Two departures `vertical_extent` reads past stay silent; neither is a site the census counts.

- **An `/Ascent` or `/Descent` absent or of another type**, in a descriptor of a font that is not
  Type 3: Table 120 requires both, and the em box is read. As a section 5.1 class it would make the
  converter refuse each font its fixtures declare without `/Ascent` — 79 of the 82 descriptors a
  grep finds in `crates/pdf-archive-convert` — and that crate is another lane's.
- **A positive `/Descent`**, read with its sign put back (`measured_extent`'s one repair): Table 120
  under Issue #190 says "shall be a number less than or equal to zero". As a section 5.1 class it
  is a new refusal of the converter's wherever such a font is drawn, and `font_metric_census` finds
  one in 42 of the corpus's 1629 font dictionaries.

Each is a class with its mapping and the converter's fixtures in one change, for a round that owns
the converter; until then the page reads the em box, or the depth, as before, and the log is silent.

## Consequences

- A malformed `/Flags` or `/DW2` now fails section 5.1 in the validator, and the converter refuses
  a file whose only departure it is, until a rewrite restates the entry.
- A font loaded with one of these classes carries it to every page that draws it (ADR 6261), in the
  page's repaired classes; the interpreter's reports, which the corpus and golden gates hash, do not
  change.
