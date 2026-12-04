# 4423 — Strokes and clips are XPS pens and clip geometry, with three stated constructions

Session 2519. Status: **accepted**. A construction of RFC 0017 §3.5.

## Context

ISO 32000-2 §8.4.3.2 to §8.4.3.6 and §8.5.4 against ECMA-388 sections 14.3, 18.6 and 19.39. Width,
caps, joins, dashes and fill rules correspond one to one; `StrokeThickness` is "in units of the
effective coordinate space (includes the path's render transform)", so a path written with the
CTM as its `RenderTransform` is stroked with the transformed pen §8.4.3.2 describes. Three things
do not correspond.

## Decision

1. **Dashes** are divided by the line width: `StrokeDashArray` and `StrokeDashOffset` are in
   multiples of the thickness, §8.4.3.6's array in user-space units. Caps apply to each dash in
   both (`StrokeDashCap` set to the cap).
2. **The miter limit.** §8.4.3.5: "When the limit is exceeded, the join is converted from a miter
   to a bevel." ECMA-388 section 18.6.7.3 clips the miter instead, "at the distance equal to the
   stroke miter limit value multiplied by half the stroke thickness value". With `StrokeMiterLimit`
   equal to the PDF limit, the joins §8.4.3.5 keeps are unclipped (their tip lies within that
   distance) and the others are clipped rather than bevelled. So: the PDF limit where no join of
   the path exceeds it; `Bevel` where every miter join exceeds it; and where both occur, the
   oracle's own stroke outline, filled.
3. **A zero-width line**, which §8.4.3.2 draws as "the thinnest line that can be rendered at device
   resolution", is written in page space with a thickness of one device pixel at the job's
   resolution, as `Stroke::device_width` gives the oracle. ECMA-388 states no hairline: a
   thickness of 0 is allowed (`ST_GEZero`, section 19.39) and is not defined as one device pixel.
4. **Clips** are `Clip` geometry with the clip's fill rule, a canvas per nesting level of the list's
   clip table. Section 18.2 recommends a consumer handle 16 nested canvases; a deeper chain is a
   fallback region (ADR 4427).

## Consequences

The filled outline in point 2 is the only case where a stroke leaves the package as a fill, and it
is the oracle's geometry, so nothing is drawn differently; the cost is markup size.
