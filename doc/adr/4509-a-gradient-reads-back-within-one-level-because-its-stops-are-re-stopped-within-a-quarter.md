# 4509 — A gradient reads back within one level, because its stops are re-stopped within a quarter

Session 2531. Status: **accepted**. Amends ADR 4424 point 1 (the tolerance) and makes its points 2
and 3 concrete; ADR 4448 point 1's bound holds for gradients unchanged.

## Context

ADR 4424 point 1 re-stopped a ramp within 1/255 a channel, and section 15.2's stops are eight-bit,
so the read-back could differ from the oracle by one and a half levels before either raster rounds,
past ADR 4448's one level. The oracle's ramp (`pdf_render::Ramp`) is already piecewise linear, and
ECMA-388 section 18.3.2 step 5 interpolates "each color component ... as well as the alpha
component" between the closest enclosing stops, which is the same function of the same stops.

## Decision

1. **The bound is ADR 4448's, derived again for a gradient.** Two values less than one level apart
   round to levels at most one apart (were they two apart, one would be at or above `m + 1.5` and
   the other at or below `m + 0.5`). The eight-bit stops cost at most half a level at each stop and,
   interpolation being a convex combination, anywhere; re-stopping costs at most its tolerance at
   the oracle's stops and, both ramps linear between them, anywhere. **The tolerance is a quarter
   of a level** (`gradient::STOP_TOLERANCE`), so the sum stays under one. Half a level would let it
   reach one exactly, where two halves round apart by two. A ramp of at most 100 stops is written
   whole, with no re-stopping error.
2. **Alpha crosses as a number.** A ramp whose stops share one alpha writes it as the path's
   `Opacity` and its stops opaque; a ramp whose alpha varies is `Construct::Shading`'s region, since
   an eight-bit alpha would spend the whole level again.
3. **Axial**: section 18.3.2 step 8 measures perpendiculars after every transform, §8.7.4.5.3 in
   the shading's space. The start point is the shading's in the list's space (which the page's root
   canvas maps by a uniform scale and a flip), the end the foot of the perpendicular from it onto
   the image of `t = 1`; both written in the path's coordinates.
4. **Radial**: a family whose circles nest is extended back to its radius-0 apex (ADR 4424 point
   3), a shrinking family read backwards; a cone or equal radii is `Construct::Shading`'s region.
5. **Extend**: `SpreadMethod="Pad"`, and an unextended end a transparent stop at its own offset
   after the coloured one (section 18.3.1.1 step 1 keeps two stops at one offset), the oracle's own
   construction. A ramp the tolerance cannot bring under 100 stops is the new
   `Construct::GradientStops`, named in the report.
6. `xps::read` reads both brushes back as §8.7.4.5.3 and §8.7.4.5.4 shadings, and nothing else.

## Consequences

A gradient on a v3 queue may still be banded by XGC (RFC 0017 §3.3); the error here is the
writer's alone. A step in a ramp — an unextended end, a stitching function's jump — is placed by
each raster's own arithmetic, so a pixel centre exactly on it may fall either side: the tests keep
their circles off pixel centres, and a page that puts one there would fail check 3 by one pixel.
Function-based, sampled and mesh shadings stay regions (ADR 4424 points 4 and 5).
