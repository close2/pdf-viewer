# 5064 — A mixed-mitre stroke under a tiling keeps its tiles

Session 2607. Status: **accepted**. Answers ADR 5045 point 4. ISO 32000-2 §8.4.3.5, §8.7.3.1,
§11.5.2; ECMA-388 section 18.7.

## Context

ADR 5045 left a stroke whose mitres §8.4.3.5 keeps at one join and bevels at another as its tiles:
ADR 4894's outline filled under the tiled brush read back 52 levels off over 1 480 pixels, where
the same outline in a solid colour reads back within one level.

## Decision

The cause is the reading, not the outline or the brush's placement. A `<Path>` filled with a tiled
brush is read as the interpretation draws a tiled *fill*: each tile cut by the region's
anti-aliased clip, so two tiles sharing an edge pixel of coverage `k` composite as
`1 − (1 − k·a)(1 − k·b)`. The interpretation draws a tiled *stroke* as its tiles in one group
shaped by the stroke's mask (§11.5.2, ADR 0735): `k·(1 − (1 − a)(1 − b))`. Planted, reading that
one path as a shaped group put the page within one level; reading every brushed fill so failed both
of `tiled_fills`' rings. A package states only "this path, this brush", so no reader can tell the
two apart, and the mixed-mitre stroke keeps its tiles.

## Consequences

`tiled_strokes`' `a_mixed_mitre_stroke_with_a_tiling_keeps_its_tiles` stands. What would change
it: a construction that states the stroke's shape as a shape — an `OpacityMask` of the outline over
a canvas the brush fills — which the reader can read as the oracle draws it.
