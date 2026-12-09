# 5558 — A word gap is measured on the page

Session 2669. Status: **accepted** and **built**. Context: ISO 32000-2 §9.4.4, §14.8.2.6.2,
§12.5.5; review 2368 finding X01; ADRs 1490, 1515. Code: `crates/pdf-model/src/content/text/readback.rs`
(`separate_text`, `move_text_cursor`), `crates/pdf-model/src/content/text/show.rs` (their three
callers), `crates/pdf-model/src/content.rs` (`Interpreter::text_cursor`'s doc). Tests: `pdf-model`
`text_suite` `word_gaps_across_transforms::two_runs_placed_by_cm_at_one_text_origin_read_as_two_words`,
`…::two_runs_placed_by_cm_one_above_the_other_read_as_two_lines`,
`…::two_widgets_side_by_side_read_as_two_words`.

## Context

An untagged page states no word breaks, so the readback infers them from where the pen moved
between two show operations (ADR 1490 reads that step in text space, ADR 1515 settles the
threshold). The cursor it measured from was the text matrix's translation and nothing else. §9.4.4
places a glyph by `Tm × CTM`, and the CTM changes between shows all the time: a `q … cm … BT … ET Q`
run, a form `XObject`'s `/Matrix` and its own `BT` starting at the identity, and §12.5.5's
annotation pass placing each appearance at its rectangle. Across any of these the two positions
were in two different spaces. Review 2368's X01 named the result: two widgets whose appearances
each say `BT 2 5 Td (…) Tj ET` read back `JohnSmith`, and two `cm`-placed runs `HelloWorld`.

## Decision

The cursor is kept **on the page**: where the last glyph left the pen under `Tm × CTM`. The next
show takes its step there and brings it back to text space through the linear part of its own
`Tm × CTM`. Where the CTM did not change this is exactly the step `Tm` alone gave (the CTM's
linear part cancels), so no page whose runs share one transform reads differently; where it did,
the two points are in one space and the step is the distance a reader sees.

The step is still read in the *new* show's text space, because the threshold it is compared with
is that show's font's space width, which is stated there (ADR 1490's reason, unchanged).

## Consequences

- Text placed by `cm`, by a form's matrix or by an annotation's placement is separated as text
  placed by `Td` is; nothing else about the heuristic moves.
- Per glyph the cursor costs one matrix product more (`text.matrix.then(state.transform)`), which
  is three multiplications and additions per component on a path that already builds the text
  rendering matrix for the same glyph.
- The cursor saved and restored around transparency groups and divided runs
  (`group_runs.rs`, `divide.rs`) is the same pair in the same space, so they need no change.
