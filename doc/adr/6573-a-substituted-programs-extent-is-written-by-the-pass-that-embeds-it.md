# 6573 — A substituted program's extent is written by the pass that embeds it

Session 2796. Status: **accepted**. Context: ADR 6493 (the two classes), ADR 6494 (section 5.1's
answer, whose last consequence this corrects), ADR 2803 (the settling pass's third condition), ADR
2146 and ADR 2278 (the substitute embedded into a copy of the file's own descriptor), `doc/questions/A48`.
Code: `crates/pdf-archive-convert/src/base_standard/descriptor_extents.rs` (`written_over`),
`crates/pdf-archive-convert/src/fonts.rs` (the simple-font route's descriptor gains),
`crates/pdf-archive-convert/src/fonts/described.rs` (`held_descriptor`). Test:
`descriptor_extent::an_unstated_extent_is_written_as_the_substituted_program_states_it` in the
`archive` suite.

## Context

ADR 6494 left one case "not built": a font that embeds no program, given a substitute, whose
descriptor states no `/Ascent` or `/Descent`, and said such a conversion is refused by the class's
name. **That premise did not hold.** The route embeds the substitute into a copy of the file's
descriptor (`embed_at_descriptor`), a new object section 5.1's answer never reads, so the first
output fails section 5.1 at the copy; ADR 2803's third condition then converts that output again as
a source, and in the second pass the copy embeds the program, so ADR 6494's own answer reads its
`hhea` and writes the extent. The test, run on the source before this change, wrote Liberation
Sans' 905.2734375 and -211.9140625 and reported `settled: ["conformance/adheres-to-the-base-standard"]`:
the whole document converted twice to write two numbers into one dictionary.

## Decision

The copy carries section 5.1's two answers when it is made, in the pass that makes it:

- **An entry the file leaves unstated is written from the program now embedded into the copy**,
  its `hhea` ascender and descender scaled to thousandths of an em, and an entry the producer
  stated stays its own. This is a restatement, not a reading: the program is in the output, its
  designer's two numbers are carried into the dictionary that describes it, and nothing is
  chosen, which is why A48's line holds as it did for ADR 6494.
- **A `/Descent` above zero is written as its negation**, as ADR 6494 writes it at the file's own
  object.

`written_over` is ADR 6494's `entries` with the program handed in rather than found in the
descriptor; `held_descriptor`, which mirrors the copy for the proof that the substitute draws as the
window drew, writes the same entries. A bare CFF substitute (the ten shipped faces outside
Helvetica) states no pair, so its copy is written without one, the output fails section 5.1, and
the settling pass finds no `hhea` either: refused by the class's name, as before.

## Consequences

- Such a document converts in one pass at 2b and 4; the test asserts `settled` is empty, and it
  failed first on exactly that assertion. veraPDF finds its eight outputs compliant, two per case.
- The composite routes (`machine_cid`, `rekeyed`, `no_descendant`, `pack`) are not changed, and
  whether any of them keeps a file's descriptor that states no extent is not read here.
