# 6149 — An annotation whose only effect is its appearance is relocated by default

Session 2743. Status: **accepted**, built. Context: ISO 19005-2 section 6.3.1, ISO 19005-4 section
6.3.1; ISO 32000-2 §12.5.2 (Table 166), §12.5.3 (Table 167), §12.5.5 (Table 170), §12.5.6.2
(Table 172), §12.5.6.18 (Table 190), Table 171, §8.11; ADRs 1099, 1120, 1123, 2051, 6126; round
record 2743.

## Context

ADR 6126 found three sources whose forbidden annotation gives a reader nothing but its normal
appearance — Isartor `6-5-2-t01-fail-c`'s private subtype and two Screens with no action (veraPDF
`6-3-1-t01-fail-d` at part 2, `fail-b` at part 4) — and whose loss ADR 1123's relocation would
avoid. Relocation ran only where an operator configured `preserve`. The question: does the
ratified amendment admit it **by default**?

## The boundary reading

The amendment (`doc/scope-ratifications.md`, *clause-driven relocation of producer-written
appearance streams*; ADR 1120 §3) is a two-part test on the **construction**: a clause requires the
move, and that clause fixes the position. Section 6.3.1 requires the annotation to go and offers
nothing in its place; §12.5.5 computes the matrix from the annotation's own `/Rect`, `/BBox` and
`/Matrix`. Neither part names who asks for it. The ratification states what may be written onto a
producer's page; whether an operator's word or the converter's default selects it is a policy
question the amendment does not reach. So the boundary admits the default, on one condition that
keeps the construction exactly the ratified one: **the producer's stream, placed where §12.5.5 puts
it, and nothing else**. ADR 1123's appended-page fallback is not taken by default: it moves the
marks onto a page the producer never wrote, which is a loss of its own and an answer an operator
chooses. Where any mark would take it, the default is not taken and the row's loss stands. No
question is owed.

## What "only effect" means, by the clauses

An annotation gives a reader only its normal appearance where all four hold
(`relocated_by_default::gives_only_its_appearance`):

1. **Its subtype has no behaviour of its own.** Table 167's Invisible flag: a subtype outside
   Table 171 with no handler is rendered "using an appearance stream specified by its appearance
   dictionary, if any". A Screen (§12.5.6.18) is "a region of a page upon which media clips may be
   played" and plays them only through Table 190's `/A` and `/AA`. Every other subtype Table 171
   names carries content of its own (a sound, a movie, 3D artwork, a file) or a handler.
2. **It states no entry but Table 166's identifying ones**: `/Type`, `/Subtype`, `/Rect`, `/AP`,
   `/P`, `/NM`, `/M`, `/F`, and `/Border`, one of "the simple border and colour characteristics"
   §12.5.5 makes an appearance stream "an alternative to". `/Contents` is text a reader shows; `/OC`
   is optional content a reader switches (§8.11); `/StructParent`, `/AF`, `/CA`, `/ca` and `/BM`
   change what is described or drawn; Table 172's markup entries (`/T`, `/Popup`, `/RC`, `/Subj`,
   `/IRT`) and Table 190's `/T`, `/MK`, `/A`, `/AA` are each something a reader could be given.
3. **Its appearance is one stream**: Table 170's `/N` alone and a stream, so no `/AS` state and no
   `/R` or `/D` a pointer selects — no state the reader can change.
4. **Its flags draw that stream on screen and on paper at the page's scale**: Print set, and none of
   Invisible, Hidden, NoZoom, NoRotate, NoView, ToggleNoView. The content stream draws it the same.

The default applies where **nobody answered the site** — no `preserve` row at any of the four
subtype rows and `forbidden-annotation` not authorised (an authorisation is an answer, and the
removal it authorised is what it gets) — and where **every** annotation the removal takes passes
the four tests, since one removal takes the whole population (ADR 2051 §4). Then the rows are
`Mechanical(ForbiddenAnnotationRemoved)`, and the report's preserved rows name each appearance
`PLACEMENT_ON_PAGE`.

## Consequences

Three sources move, each at 2b, 2u, 4 and 4e: twelve conversions, every output passing our
read-back and veraPDF 1.30.3. The other 19 sources the subtype rows stop keep their loss. A tagged
document keeps it too: ADR 1163's refusal sends its marks to an appended page, which the default
does not take.
