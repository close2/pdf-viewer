# 4480 — A glyph a run cannot carry stays a path, and is counted by its reason

Session 2527. Status: **accepted**. ADR 4422 point 3; trap 5.

## Context

Some glyphs cannot be a glyph of a run. Its outline may be one the font cannot hold, its fill may
be a paint section 12.1's `Fill` cannot state, or its fill may not be in the written list at all.
Such a glyph keeps its mark but loses its text, and a loss that says nothing is trap 5's failure.

## Decision

1. Such a glyph is written as the path it was: a shared `PathGeometry` where it repeats, or inline.
   Inside a region, it is the oracle's pixels.
2. `Written::glyphs` counts the glyphs written in runs. It also names, for each page and reason,
   those that stayed paths: `OutlineNotCarried` (an open subpath, or past ±1 023 ems); `FontFull`
   (65 535 glyphs); and `NotAGlyphFill`. The last covers a pattern or shading paint, a soft mask, a
   singular transform, or a fill inside a region or one the interpretation regrouped.
3. Type 3 glyphs, the stroke of modes 1, 2, 5 and 6, and the clip-only modes are outside the table
   (ADR 4477). They are paths, canvases and clips as ADR 4422 point 3 states. They are not counted
   here, because the table never named them.

## Consequences

On the four samples and ADR 4340's fixtures, no named glyph stayed a path.
