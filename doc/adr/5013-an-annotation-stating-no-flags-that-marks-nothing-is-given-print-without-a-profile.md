# 5013 — An annotation stating no flags that marks nothing is given Print without a profile

Session 2601. Status: **accepted**; succeeds ADR 4853's first decision, whose classification and
sentence stand. Built in `pdf-transform` (`archive/decision.rs`'s `print_marks_nothing` and its arm
in `answer_of`, `archive/mod.rs`'s `decided_by_the_file` and `printing_costs_nothing`). Context:
`doc/questions/A2079` (the owner, 2026-12-07: "good compromize. agreed"), `doc/questions/A448`,
ADR 1942; ISO 19005-2 and ISO 19005-4 section 6.3.2; ISO 32000-2 §12.5.3 Table 167, §12.5.2 Table
166, §12.5.4 Table 168, §12.5.6.5.

## Context

ADR 4853 read, off Table 166 and Table 168, when every annotation stating no `/F` makes no mark — a
`Link` with no `/AP` whose border width is 0 or whose `/C` is empty — and named that the loss
`annotation-printing` then costs nothing, while keeping it asked for because A448 keeps the Print bit
the person's or the profile's decision. Q2079 asked whether that case should decide itself, and A2079
says it should, with A448 unchanged wherever an annotation may mark.

## Decision

1. **The row is mechanical where every flagless annotation marks nothing.** `answer_of` routes
   `Loses(AnnotationPrinting, AnnotationFlags)` to `Mechanical(AnnotationFlags)` where
   `FlaglessAnnotations::MarkNothing` holds and the rewrite has no obstacle. Table 167's Print is a
   statement about paper and such an annotation puts nothing there, so no reader sees or prints a
   difference: nothing is lost, and a rewrite that loses nothing is not a decision for a profile.
2. **It comes before a configured answer.** A profile answers refusals; this is none. Left to
   `configured`, `no-data-loss` and `state-every-loss`'s `try = ["append-statement", "discard"]`
   would remove the links and state them — losing what the rewrite keeps whole. `decided_by_the_file`
   is asked first, for this row only.
3. **The report still says why.** `Decided::in_this_file` carries ADR 4853's sentence beside the
   mechanical decision as it did beside the loss, so a reader of a `refuse-any-loss` report sees why
   nothing was asked.
4. **A448 is unchanged where one may mark**: one annotation outside ADR 4853's reading — an absent
   `/C`, a `/BS` width over a zero `/Border`, any other subtype — makes the whole row the loss.

## Rejected

- **Per annotation** (Print for the ones that mark nothing, the loss for the rest): the row is one
  rewrite over one population, and splitting it would be a second rewrite for a mixed document the
  owner's answer did not ask about.
- **Leaving the configured answer first**: a discard of a link that prints nothing under a profile
  named `no-data-loss` is the opposite of what either the profile or A2079 asks for.

## Fixtures

`tests/archive.rs`'s `an_annotation_stating_no_flags_that_marks_nothing_is_given_print_without_a_profile`:
three shapes at 2b and 4 convert under `refuse-any-loss` with the row mechanical, the sentence
named and `/F 4` written, their outputs passing our validator and veraPDF; under `no-data-loss` the
link is kept; a link that strokes a border, alone and beside one that marks nothing, is still asked.
It failed first (`Unauthorised` where `Mechanical` was wanted) with the arm absent.
