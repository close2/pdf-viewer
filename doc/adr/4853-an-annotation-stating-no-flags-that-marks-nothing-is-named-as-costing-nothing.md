# 4853 — An annotation stating no flags that marks nothing is named as costing nothing

Session 2581. Status: **accepted** for the classification and the report; the decision it would
change waits on `doc/questions/Q2079`. Built in `pdf-transform` (`archive/prepare/
annotations_and_attachments.rs`'s `flagless_annotations`, `archive/mod.rs`'s
`printing_costs_nothing`, `report::Decided::in_this_file`). Context: ADR 1942 (the loss
`annotation-printing`), `doc/questions/A448`; ISO 19005-2 and ISO 19005-4 section 6.3.2; ISO
32000-2 §12.5.3 Table 167, §12.5.2 Table 166, §12.5.4 Table 168, §12.5.6.5; `doc/todo/81`.

## Context

`annotations/flags-entry-present` was the PDF/UA corpus's largest archive refusal class: 40 inputs
at 2b over the whole corpus, 12 of the walk's 42 at 2a. 34 of the 40 hold nothing but `Link`
annotations with no appearance dictionary and a border width of 0. A448 keeps writing `/F 4` into
an annotation stating no `/F` a loss to authorise on a run with no profile, and its reason is the
file's own statement: Table 167 reads such an annotation as "never print", and writing the bit
contradicts that, which is the profiles' decision and not the converter's.

## Decision

1. **The loss stays one to authorise, exactly as A448 says.** A round does not narrow an owner's
   answer by reading it; Q2079 asks whether the case below should decide itself, and the build
   that would do so is one match arm in `answer_of`, not written.
2. **What the file makes the loss cost is said beside it.** Where every annotation the rewrite
   reaches makes no mark, `Decided::in_this_file` carries a sentence saying so, in the text report
   (under the decision and in the refusal a person reads) and in the JSON (`in_this_file`), so
   whoever authorises the loss, or writes a profile, knows its cost here is nil.
3. **"Makes no mark" is read off the standard, not off this renderer.** A `Link` (the subtype
   section 6.3.3 exempts from the appearance dictionary) that states no `/AP` is drawn as
   §12.5.6.5's border alone, and Table 166 and Table 168 state the two ways that border is no
   mark: a width of 0 ("no border shall be drawn"; `/BS` deciding over `/Border` where both are
   stated, per Table 166's NOTE) and a `/C` of no elements ("No colour; transparent"). An absent
   `/C` is not counted: the table states no default for it, so such a link may draw.

## Rejected

- **Making the row `Mechanical` for such a document now**: it narrows A448 before the owner
  replies (the orchestrator's hold of 2026-12-07); it waits on Q2079.
- **Asking `pdf_model::appearance::for_annotation` whether the window draws anything**: that reads
  an absent `/C` as no colour, a reading the table does not state.
- **Counting a zero-area `/Rect`**: a degenerate shape may still paint under §10.7's scan
  conversion, so it is not provably no mark.

## Fixtures

`tests/archive.rs`'s `an_annotation_stating_no_flags_that_marks_nothing_is_named_as_costing_nothing`
(width 0 by `/Border`, by `/BS` over `/Border`, `/C []`: each still asked for and named; and a
`/BS /W 1` link named nothing), failing first with the sentence disabled; its authorised outputs
pass veraPDF at 4.
