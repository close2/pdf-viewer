# 5095 — A mixed-mitre tiled stroke is its outline masking the brush

Session 2611. Status: **accepted and built** (`PageWriter::masked_tiled_stroke`, and the reader's
masked canvas of one tiled path). Answers ADR 5064's consequence. ISO 32000-2 §8.4.3.5, §11.5.2;
ECMA-388 sections 13.8 and 18.7.

## Context

ADR 5064 kept the tiles of a stroke whose mitres §8.4.3.5 keeps at one join and bevels at
another: its outline filled with the brush is read as a fill, each tile cut by the outline's
anti-aliased clip, `1 − (1 − k·a)(1 − k·b)`, where the interpretation draws a tiled stroke as its
tiles in one group shaped by the stroke's mask, `k·(1 − (1 − a)(1 − b))`. It named the
construction that states the shape as a shape.

## Decision

Where a job asks for path brushes, such a stroke is a `<Canvas>` whose `OpacityMask` is a
`VisualBrush` of ADR 4894's outline filled black, and whose one child is a `<Path>` two device
pixels past the outline's device bounds filled with the tiling's brush. Section 13.8 multiplies the
canvas's composed content by the mask's alpha, `k`; the content at an outline pixel is the cover's
whole pixel of tiles, `1 − (1 − a)(1 − b)`. The reader reads that canvas as the tiles in one
group under the mask, the interpretation's own construction. The reading needs nothing the markup
does not say.

## Consequences

`tiled_strokes`' `a_mixed_mitre_stroke_with_a_tiling_is_its_outline_masking_the_brush` (failed
first, the reader refusing the brush in a masked canvas) reads back within the level keeping every
mark. It prints only where path brushes are asked for (ADR 5093).
