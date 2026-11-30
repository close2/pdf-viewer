# 4111 — A form begun in other colour spaces is walked again

Session 2419. Status: **accepted**. Context: ADR 3697; ADR 3790; ADR 4083's Y19 section, whose
colour-space half this replaces; ISO 32000-2 §8.6.8, §8.10.1, §12.5.5, §11.6.5.1, §8.7.3.1.

## The gap

The survey walks a stream once per page and route (`Walk::visited`). ADR 3697 has a form begin in
the colour spaces in force at its `Do`, so whether its colour operators fit (§8.6.8) depends on
the start. A second invocation in other spaces was not walked. ADR 4083 then cleared the record's
`began_in`, so `as_drawn` respelled nothing in the form. That keeps a write from being wrong. It
does not find a repair the interpreter makes under the second start.

The case that shows it: a page paints a form after `/CS0 cs` (a `Lab` space), and an
annotation's appearance names the same form. The appearance starts in §8.4.1's initial state, on
the same page and route, so it was a revisit. The form's `1 0 0 scn` fits `Lab` and does not fit
`DeviceGray`, where the interpreter draws it as `rg`. The survey found no repair, and `as-shown`
wrote the file unchanged as conforming. The order of the two routes decided the answer.

A second, smaller gap was in ADR 4083's transitive clearing. It compared the whole `Spaces` value
of a child with its parent's start, so a parent that set its own fill space and left the stroking
space inherited did not pass the second stroking space on.

## Decision

`Walk::visited` is keyed by the stroking and non-stroking component counts the stream begins in.
A stream begun in other spaces on the same page and route is walked again and gets its own
record. Its children are reached under the spaces it hands on. A child begun in the same spaces as
before is a revisit; one begun in other spaces is walked again. `as_drawn`'s `streams_began_in`
already judges a stream recorded in two starts in neither (ADR 3697), so nothing changes there.

The colour-space half of ADR 4083's clearing is removed: a second start is now a second walk.
The leading half stays. A leading changes no judgement of the survey's, and `as_drawn` only needs
to know it is not one value.

## Cost

A form is walked at most once per distinct pair of counts per page and route. The depth bound,
`MAX_STREAMS` and the token budget bound it as they bound every walk. A form painted in several
spaces on one page records its observations more than once. The soft-mask route (ADR 3790)
already did that, and the consumers take records as a list.

## What was checked and stands

- **Another page**: each page walks the form afresh, and `streams_began_in` merges the records
  by object.
- **A soft mask's group**: walked from the initial state under its own route key, so it was
  already a second walk.
- **A tiling pattern's cell**: it begins in its parent's starting spaces, so a parent begun twice
  now reaches it twice.
- **Past the survey's depth**: a form reached beyond `MAX_FORM_DEPTH` is not walked, and the survey
  says it stopped short. `as_drawn` may respell the form from the shallow record. Its proof
  (`drawn_the_same`) draws the page with the interpreter, whose depth bound is larger. That
  proof refuses a write that draws the deep invocation differently, so the class stays refused by
  its sentence. A test keeps this.

Tests: `survey::tests::a_form_begun_in_other_spaces_is_walked_again_with_what_it_hands_them_to`,
`archive/repaired_operators.rs::a_form_reached_along_another_route_in_another_space_is_judged_in_no_space`
(it failed on the annotation route before this change) and
`::a_form_painted_past_the_surveys_depth_is_judged_in_no_space` (it passed before; it is kept).
