# 6198 — Print given at part 4 where no flagless annotation states an appearance

Session 2749. Status: **accepted**, built. Context: ISO 19005-4 section 6.3.2; ISO 32000-2 §12.5.3
Table 167; `doc/questions/A448`, `A2079`, `Q2235` and its answer `A2235`; ADRs 4853, 5013, 6078.

## Context

ISO 32000-2 Table 167's Print entry ends: "If the annotation does not contain any appearance
streams this flag shall be ignored." Q2235 asked whether that lets `annotations/flags-entry-present`
decide itself at part 4, whose base standard is ISO 32000-2, where no annotation the rewrite gives
`/F` has an appearance stream. The owner agreed (option 1), keeping A448 at part 2, whose base
standard's Table 165 has no such sentence.

## Decision

`prepare::flagless_annotations` reads a third answer, `FlaglessAnnotations::PrintIgnored`: at a
part 4 target, at least one flagless non-`Popup` annotation, one of them may mark, and none states
`/AP`. `decision::print_ignored` makes the row `Mechanical(Rewrite::AnnotationFlags)` beside
A2079's `print_marks_nothing`, before any configured answer, and the decision says why
(`PRINT_IGNORED`). An `/AP` that is present is read as an appearance, whatever it holds.

Three tests of A448 used part 4 links with no appearance; each now states one, so they keep
exercising the asked loss, and ADR 5013's stroked-link case is asked at part 2.

## Consequences

- `a_flagless_annotation_with_no_appearance_stream_is_given_print_at_part_four` failed first as
  `Unauthorised`, with `print_ignored` answering no.
- Conversions moved, of round 2721's 100 stopped by this row alone at a part 4 target: round record 2749, each output passed by this tree's read-back and veraPDF.
