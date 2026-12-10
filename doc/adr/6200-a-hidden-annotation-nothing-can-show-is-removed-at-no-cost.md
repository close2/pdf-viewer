# 6200 — A hidden annotation nothing can show is removed at no cost

Session 2749. Status: **accepted**, built. Context: ISO 19005-2 and ISO 19005-4 section 6.3.2; ISO
32000-2 §12.5.3 Table 167, §12.6.4.11, §12.6.4.17, Table 178, Annex K; ADRs 1234, 6149, 6150.

## Context

ADR 6150 left one source of `annotations/printable-and-visible` for a construction of its own:
veraPDF part 4 `6-3-2-t02-fail-b`, a Line with `/F 6` (Hidden and Print) and nothing but its
appearance, `/L` and a zero `/Border`. Table 167's Hidden reads "Do not render the annotation or
allow it to interact with the user", so while it stays set the annotation gives a reader nothing,
and the question was what in the output can clear it.

## The reading

A hide action (§12.6.4.11) and a script (§12.6.4.17's JavaScript action, or an XFA form's, Annex
K) can. A conversion adds no action, so where the source holds none of them the output holds none.
The source is read whole: every object, at any nesting, for an action of type `Hide` or
`JavaScript` or a `/JS`, and the form for `/XFA`. The fixture holds none.

ADR 6149's entry test is kept, with one addition: Table 178's `/L`, a Line's end points, the
geometry the appearance draws, which §12.5.5 makes the appearance decide over. ADR 6149's subtype
test is not needed: a hidden annotation's subtype gives nothing either.

## Decision

`hidden_for_good::met_by_removing_nothing_shown` makes the row `Mechanical(HiddenAnnotationRemoved)`
where nobody answered the site, every annotation the removal takes (no popups) has Hidden set, ADR
6149's entries plus its subtype's geometry and one `/N` stream, and nothing in the source can clear
the flag. The removal is the same rewrite. ADR 1234's test now states a `/Contents`, and keeps the
asked loss.

## Consequences

- `a_hidden_annotation_nothing_can_show_is_removed_without_a_profile` failed first as
  `Unauthorised`, with the predicate answering no.
- Conversions moved: the one source at 2b, 2u, 4 and 4e, each output passed by this tree's read-back and veraPDF.
