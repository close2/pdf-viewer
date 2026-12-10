# 5677 — The conversion names its own writings that the licence did not judge

Session 2684. Status: **accepted**. Context: review 2320, L11 (G6), the converter's half; ADR 5637
(the validator's half); ADR 0947 (the second verdict).

## Context

The converter writes a file only where a second validation of its output conforms, and that
verdict licenses everything it wrote. ADR 5637 gave the validator `pdf_archive::unjudged`, which
names the objects of a file that four `Unchecked` rows did not judge — font programs, ICC profiles
under two editions, a destination profile, XMP packets — and left to this lane the intersection
with what the conversion itself wrote. Without it the report listed each unchecked row's reason,
the same sentence in every report, and never said that *this* output holds a packet this program
wrote and nobody judged.

## Decision

`Achieved` carries `unjudged_writings`: per unchecked row, the output's objects under it that the
conversion wrote. `archive::unjudged::writings` reads `unjudged` over the output and its verdict,
and over the source and the source's verdict, and an output object is the conversion's unless the
source holds a stream with the same stored bytes under the same resolved `/Filter` and
`/DecodeParms`. **Bytes, not object numbers**: the output is numbered afresh and a settling pass
converts the first output again, so no number survives from source to written file, while a
producer's program carried through both passes keeps its bytes. A stream only re-encoded counts as
written; those bytes are this program's.

The comparison errs one way: each list is bounded by `Named`, so past that bound an output object
matching an unnamed source object is counted as written — which says the licence did not judge it,
true of every object in the list. The report prints each row as "not judged, and written by this
conversion" under the second verdict, and the JSON carries `unjudged_writings`.

**Not done: the review's strict re-read of each writer's output.** ADR 5637's reason stands: what
is stricter than the reader's own refusal is the format validator the rows say is absent.

## Consequences

- A copied source (ADR 1006) names nothing: it wrote nothing.
- Tests: `archive::unjudged::tests::{a_written_object_the_licence_did_not_judge_is_named_and_a_carried_one_is_not, an_output_without_those_objects_names_nothing}`,
  `archive::the_report_names_the_writings_its_licence_did_not_judge` (a fresh packet named, the
  carried destination profile not).
