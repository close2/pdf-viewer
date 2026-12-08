# 5083 — A clip's figures are written already placed

Status: **accepted and built** (`print_job::xps::write`'s `open_clip` and its image clip). ECMA-388
section 11.2.1.1; ADRs 4428, 5062.

## Context

CI run 48045901807 printed `tiling-fill.pdf` through Microsoft Print to PDF as a blank page
(similarity 0.792). Every tile is a canvas clipped to its cell, and the writer stated the clip as
the cell's square with the tile's placement in the `PathGeometry`'s `Transform` attribute. The
printed PDF's content stream clips each tile to the untransformed square at the origin
(`0 0 m 12 0 l 12 12 l 0 12 l h W n`, no `cm` before it) and then draws the tile at its place, so
nothing survives the clip. The driver drops a clip geometry's `Transform`. The same run's
`stated-constructions.pdf` shows it too: its clip's `Transform="1,0,0,1,340,330"` came out at the
origin, and the page passed only because what it lost was small. Main wrote the same construction;
2607's switch of the ring to tiles (ADR 5062) is what put 819 such clips on one page.

## Decision

The writer applies the clip's transform to its figures and states no `Transform`. Section 11.2.1.1
makes `Transform` optional, a matrix "applied to all child and descendant elements of the path
geometry", so without it nothing is applied and the markup means what it meant before. An affine map
takes a cubic Bézier to the Bézier through its mapped control points, so nothing is flattened
(`Path::extend_transformed`). The image's unit-square clip is written the same way. The reader
takes an absent `Transform` as the identity, so check 3's read-back reads both forms.

## Consequences

A clip's figures carry the tile's coordinates instead of the cell's, so a page of many tiles
repeats no shared clip text. That cost is the same as the tiles' own `RenderTransform`s. Whether
the ring now prints at check 3's similarity is CI's `tiling-fill` row to say. If it does not,
ADR 5062's drifting brush was this same dropped clip, and the brush is worth asking about again.
