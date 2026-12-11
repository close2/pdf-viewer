# 6494 — A descriptor's extent is written as the font states it, inside the whole-file rewrite

Session 2786. Status: **accepted**. Context: ADR 6493 (the two classes), ADR 3521 (section 5.1's
answers), `doc/questions/A48` (state an interpretation the standard defines; never fill in an
absence). Code: `crates/pdf-archive-convert/src/descriptor_extents.rs`,
`crates/pdf-archive-convert/src/base_standard.rs` (`Answered::descriptors`),
`crates/pdf-archive-convert/src/rewrite/values.rs` (`restate_descriptor_extent`). Tests:
`descriptor_extent::a_descent_above_zero_is_written_as_the_depth_it_states` and
`descriptor_extent::an_unstated_extent_is_written_as_the_program_states_it` in the `archive` suite;
`descriptor_extents::tests::a_depth_above_zero_is_put_below_it_in_its_own_type`.

## Context

Section 5.1 is answered by the whole-file rewrite where every repair is one the rewrite leaves
behind: the output is the repaired reading in the serializer's syntax (ADR 3521). A descriptor's
entries cross that rewrite as the file wrote them, so without a write of its own each class of ADR
6493 stays in the output, and the output's check refuses the conversion naming it. Both tests
failed first that way: neither file converted at 2b or 4.

## Decision

When section 5.1 failed and the log holds either class, `base_standard::answer` finds every
descriptor a `/Type /Font` object names whose extent departs, and the rewrite writes into each, at
the descriptor's object, while it writes section 5.1's answer:

- **A `/Descent` above zero is written as its negation**, in the number's own type. That is the
  producer's measurement in the sign Table 120 states, and the reading this viewer already gives
  it; nothing a reader of ISO 32000-2 reads is lost.
- **An entry left unstated is written from the embedded program's `hhea` table** — ascender or
  descender, scaled from its em to thousandths — and an entry the producer stated stays its own.
  **This is mechanical only because the program states it**: the designer's own number is carried
  into the dictionary describing the program, and nothing is chosen. That is also why A48's line
  holds: the value is not absent from the file, only from one of its two places, as every number
  ADR 2146's descriptor for a font named alone writes is the viewer's own or the program's.
  A Type 1 or bare CFF program states no such pair; one measured off its outlines would decide
  which glyphs are the accented characters Table 120 excludes, which is a reading, not a
  restatement. That descriptor, one that embeds no program, and one whose program states a
  descender above its baseline are not written, and the output's check refuses the conversion
  naming the class.

The row stays `Mechanical(WholeFileRewritten)`, counted once as before: no loss is added, so no
`--authorise` changes what happens and no history entry is owed (ADR 3494's rule is for losses).

## Consequences

- Liberation Sans' page converts at 2b and 4 with `/Descent 212` written `-212`, and with an absent
  entry written 905.2734375 or -211.9140625; veraPDF passes all eight outputs.
- Not built: a substituted program's statement written where the source embeds none, which this
  conversion's embedding route would need to take into the descriptor it keeps (`held_descriptor`).
  Until a round builds it, such a font's conversion is refused by the class's name.
