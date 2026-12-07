# 4894 — Mixed mitres are the stroke's outline, filled

Session 2586. Status: **accepted**. Builds ADR 4423 point 2 for a path of lines; review 2584's
stale row "miter limit". ADRs 0280, 4782, 4783, 4810; ECMA-388 sections 18.5, 18.6.7.3; ISO 32000-2
§8.4.3.4, §8.4.3.5.

## Context

§8.4.3.5: "When the limit is exceeded, the join is converted from a miter to a bevel." ECMA-388
section 18.6.7.3 clips the miter instead, "at the distance equal to the stroke miter limit value
multiplied by half the stroke thickness value". A path whose limit keeps some mitres and bevels
others has no pen: `StrokeMiterLimit` draws the second kind as a clipped spike, `Bevel` loses the
first. CAD drawings and forms hold many such polylines; each was the oracle's region (`MitreLimit`).

The first construction tried here was a bevelled pen with each kept mitre's kite filled beside it.
It failed its own test: where the kite's edge meets the stroke's at a corner `A` of the bevel, both
shapes anti-alias the same outer edge across one pixel, and two partial coverages composite as
`a + b − ab` rather than add — 9 levels light at both corners. Two elements cannot be one union at
a pixel they share; only one geometry can.

## Decision

1. **One path, filled under the non-zero rule**: the stroker's outline with bevel joins
   (`tiny-skia`'s `PathStroker`, the oracle's stroker, at its resolution scale for the command's
   placement) and each kept mitre's triangle from `pdf_render::mitre_wedges`, whose base is the
   bevel's outer edge. A mitre join is a bevel join plus that triangle, so the union is §8.4.3.4's
   mitred outline exactly — the construction the oracle itself draws where its library refuses a
   mitre (`render-cpu`'s `draw_long_mitres`). One element, so an alpha is one `Opacity`.
2. **Lines only**. A curve the oracle may cut into pieces where it bends tighter than the
   half-width; a dash decides which joins exist; a segment of no length is §8.5.3.2's mark apart
   from the outline (ADRs 4782, 4783); a width at or under `unmeasurable_width` is §10.7.4's
   substitution. Each stays `MitreLimit`'s region.

## Consequences

The stroke leaves the package as a fill, the oracle's geometry, so nothing is drawn differently;
the cost is markup size. `print-job` depends on `tiny-skia`, already in the workspace through
`render-cpu`. `stated_constructions.rs` reads the fill's `F1` and finds the kept mitre's corner
inked, ten units up the refused mitre's bisector paper (where section 18.6.7.3's clip would ink),
and the bevel's notch at one half of ink under an alpha of one half.
