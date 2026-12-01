# 4076 — A form whose box the clip does not meet, and which leaves only marks, is not entered

**Amended by ADR 4204**: a culled form whose reading would reach the depth bound is read once per label and bound, so its depth report is said.

Session 2410. Status: **accepted and built**. The owner's amended answer `doc/questions/A1135`, its
second point. Code: `pdf-model`'s `content/markless.rs` (`Interpreter::leaves_only_marks`,
`Question::MarksOnly`), `content/xobject.rs` (`draw_shown_xobject`), `content/marked.rs`
(`Interpreter::clip_extent`). Tests: `tests/hostile_budgets.rs`
(`a_fan_out_that_paints_behind_a_disjoint_clip_is_not_entered`,
`a_form_whose_box_touches_the_clip_is_entered`,
`a_form_that_shows_text_behind_a_disjoint_clip_is_still_read`). Companion of ADR 4075.

## Context

ADR 4075 leaves unread a form that marks nothing. A fan-out whose leaf paints is still 2^40
readings, each keeping a stroke the memory bound charges; hidden behind a clip that the forms'
boxes do not meet, every one of those strokes lands nowhere.

## Decision

§8.10.1's `Do` "c) Clips according to the form dictionary's BBox entry", and §8.5.4 makes a clip
the intersection of what is there with the new path: "the new clipping path shall be the
intersection of the current clipping path with the path". The box's clip is made at the `Do` as
always; where the chain it ends admits nothing — `DisplayList::clip_bounds` is `None`, its bounds
being over-estimates taken from control points, so `None` is exact — nothing the form paints lands
anywhere, and the form is not entered **if it leaves nothing but marks**, decided once from its
bytes as ADR 4075's answer is. Read regardless: a form that shows text (Table 107), opens marked
content (§14.6), sets `gs` or a pattern with `scn`/`SCN` (whose group or cell is not decided here),
states `BI`, or invokes an image or form carrying `/StructParent` or `/Measure`, or a form with
`/StructParents` or `/Ref` — because its text, its structure and its measurements are a reader's
whether or not its ink is visible, and the display list's readback keeps clipped text today.
Bounds that meet on an edge are not disjoint (`Rect::intersection` admits a degenerate rectangle),
so a touching box is entered.

## The pixel question

A rasteriser builds each clip's mask from coverage, so two paths that do not meet can both partly
cover one pixel, and a product of their masks is then not zero although their intersection is
empty. Not entering such a form removes that fraction of a pixel. §8.5.4's region is the
intersection of the two shapes, which is empty, so the form not entered is the reading the clause
states; the bleed was the rasteriser's estimate of an empty set. `tests/raster_golden.rs` held the
corpus's rasters to the digests main writes, and the round's record says what it found.
