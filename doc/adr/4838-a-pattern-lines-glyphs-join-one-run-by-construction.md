# 4838 — A pattern line's glyphs join one run by construction, with no tolerance

Session 2579. Status: **accepted**. Revises ADR 4746 point 2. ADRs 4448, 4746, 4840; ISO 32000-2
§8.7.2, §9.4.4; ECMA-388 sections 12.1.3, 12.2.

## Context

ADR 4746 point 2 joined a glyph to a run only where its brush, stated in the run's space, was the
run's to the byte, and found a pattern line in practice one run per glyph; record 2566 left a
tolerance "derived from the brush" to be built.

## The derivation

§9.4.4's text rendering matrix is "recomputed before each glyph is painted", but a pattern does not
follow it: §8.7.2 maps pattern space to the default coordinate space of the page "independent of the
transformation in effect at the time the pattern is used". So every glyph of a line shown in one
shading pattern is filled by one field, and the interpretation states it once — each glyph's
`Paint::Shading` is the pattern's shading, its `transform` the pattern matrix into the list's space,
the same `f32`s for every glyph. A run's brush is that field seen from the run's `RenderTransform`
(ADR 4840), and every glyph of the run shares that transform, so every glyph's brush is computed from
the same numbers by the same operations: **equal to the byte**. A tolerance would be a bound on a
difference that cannot arise. The per-glyph difference ADR 4746 saw was the brush composed through
each glyph's own transform, the defect ADR 4840 removes; with it removed the test pattern line of 22
glyphs at an unrounded size and unrounded origins, and the CI fixture's line, are each one run.

The bound such a tolerance would have needed is recorded for a future brush that is computed per
glyph: the run's field may be displaced from the glyph's own over the glyph's device extent by no
more than `runs::PLACEMENT_BOUND`, the bound section 12.1.3's advances already hold each glyph's
outline to (ADR 4448), its largest value at a corner of the extent because the displacement is affine.

## Decision

No tolerance is built; ADR 4746 point 2's byte equality stands and is now met by every glyph of a
pattern line. A glyph whose pattern is placed elsewhere states another brush and starts its own run.
Tests: `gradients.rs` `a_line_under_one_shading_pattern_is_one_run` (failed first: 10 runs for 22
glyphs) and `a_glyph_under_a_moved_pattern_starts_its_own_run`.
