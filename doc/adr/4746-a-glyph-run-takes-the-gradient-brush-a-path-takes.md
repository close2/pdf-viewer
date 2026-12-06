# 4746 — A glyph run takes the gradient brush a path takes

Session 2566. Status: **accepted**. ADRs 4422, 4480, 4509, 4702, 4703; ECMA-388 sections 12.1, 12.2,
13; ISO 32000-2 §8.7.3.3, §9.2.3.

## Context

A line filled with a shading pattern printed as marks with no text layer: `runs` took a glyph fill
only in a solid colour, so a pattern-filled glyph stayed a `<Path>` (record 2562, item 3). ECMA-388
section 12.2, of `<Glyphs.Fill>`: "The Fill property specifies the brush that fills a glyph. Any
brush can be used." Section 13 opens: "Brushes are used to paint the interior of the geometric
shapes defined by a <Path> element and the characters rendered with a <Glyphs> element."

## Decision

1. **A glyph fill painted with a shading is a glyph of a run** where the writer has a brush for the
   shading (axial and radial gradients, ADR 4509; meshes, ADRs 4702 and 4703). The brush is the one
   a `<Path>` filled with that shading takes, moved into the run's space: the shading's transform
   composed with the glyph's onto the page and with the inverse of the run's `RenderTransform`, so
   the same marks are seen from the run. It stands in the run's `<Glyphs.Fill>`, and its one alpha is
   the run's `Opacity`.
2. **A glyph joins a run only where its brush, stated in the run's space, is the run's to the
   byte.** The interpreter places each glyph's pattern by its own transform, and the composed
   numbers differ in their last bits from glyph to glyph, so a pattern line is in practice one run
   per glyph: text kept, a larger package. A tolerance to join them would have to be derived for
   each brush's geometry, and was not taken here.
3. **A tiling pattern stays its tiles.** The interpretation states a tiling-filled glyph as the
   tiles under the glyph's clip (`pdf_model::content::pattern`), not as a paint, so there is no fill
   a run could take; a `VisualBrush` with `TileMode="Tile"` would state it, and needs the cell
   carried as a paint. Until then such a glyph is counted `NotAGlyphFill`, as before, and the job's
   report says so.
4. **The reader reads a brush-filled run** back into one shaded fill per glyph, each glyph's shading
   taken from the run's space into the glyph's, so check 3 compares it as it compares a path.

## Consequences

The brush's wrapper moved from `gradient` and `mesh` to the writer, which names the property
element of what it fills. A shading no brush states stays a path, and its region is decided as a
path's is.
