# ADR 5270 — A stroke body under one level of a device pixel is substituted on the device too

Status: accepted, 2026-12-08. Session 2633, `doc/todo/11`'s first remainder.
Context: ADRs 0226 and 0268 (the processor's two constructions), 0419 (the reading of §10.7.4 for
an anti-aliasing device), 1102 (a substitute is owed only under one level), 0702, 1877, 2884 and
2902 (a scene kept across views asks its view's questions again).

## Context

ISO 32000-2 §10.7.4 states the purpose of its scan conversion rule, and applies it to strokes:

> This ensures that no shape ever disappears as a result of unfavourable placement relative to
> the device pixel grid, as might happen with other possible scan conversion rules.

ADR 0419 settled that for an anti-aliasing device the one unconditional requirement left is that
no shape disappears. `render-cpu` meets it for a stroke's body at every width: under
`pdf_render::unmeasurable_width` — one level of 255 of a device pixel, ADR 1102's boundary — it
strokes the band one device pixel thick (`band_substitute_width`) and carries the width it gave up
in the paint's alpha, floored at one level by `expressible_coverage`.

`render-raster` took no such substitution. It hands quorra the document's own width, and quorra
states a body's exact area in each pixel, which at 0.002 and 0.001 of a device pixel is under one
level everywhere and is written as nothing. `doc/todo/11` recorded it as the one sub-pixel mark
still lost on one backend, and `sub_pixel_coverage.rs` held the processor alone.

## Decision

`render-raster` makes the processor's substitution, at the processor's boundary, for the body
only, and only where its other substitutions are made (a solid paint, outside §11.4.6's knockout):

- `thin_line` declines a segment whose body is under one level at this view, so the encode's
  general route takes it; a raster line states an exact area, which is the route that lost it.
- The general route strokes `solid` (after §8.5.3.2's splits and §8.4.3.6's dashes, cut at the
  stated width) at `band_substitute_width`, butt-capped, at `expressible_coverage(rest × w / W)`;
  a round or projecting cap is its own mark, `sub_pixel_caps` at `enlarged_mark_at`'s coverage, as
  the processor states it. The scene consumes its view.
- A scene that measured a body rather than substituting it keeps **one number**, the thinnest such
  body in device pixels (`MeasuredBodies`). At another view the body is at least
  `thickness · min_stretch(view⁻¹ · view')` thick, because the smallest singular value of a product
  is at least the product of the smallest; where that bound is above one level the kept scene is
  that view's build, and where it is not the scene is rebuilt. A record per stroke was the other
  construction, and was not taken: a page of strokes would carry one each and ask each at every
  view, where the bound costs a `min` per stroke and one question per page.

## Consequences

- The test is `a_rule_under_one_level_of_alpha_still_marks_both_rasters`, which failed on the
  device at 0.002 and 0.001 at 0° and 30° before this change.
- Only a body the device could not hold moves, so no page this tree measured changes: the thinnest
  stated sub-pixel stroke over 1005 first pages is 0.05 of a device pixel (`doc/todo/11`).
- A zoom far enough out takes a page's thinnest measured body under one level, and the kept
  scene is then rebuilt rather than kept.
