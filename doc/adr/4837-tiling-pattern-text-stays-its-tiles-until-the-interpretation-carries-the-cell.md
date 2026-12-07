# 4837 — Tiling-pattern text stays its tiles until the interpretation carries the cell

Session 2579. Status: **accepted** (a construction declined, its shape written down). ADRs 0028,
0735, 4422, 4746, 4838; ISO 32000-2 §8.7.2, §8.7.3.1 to §8.7.3.3; ECMA-388 sections 12.2, 13.3,
13.4, 18.7.

## Context

ADR 4746 point 3 keeps a glyph filled with a tiling pattern as the tiles under the glyph's clip,
counted `GlyphAsPath::NotAGlyphFill`, so its text is missing from the printed page's text. ECMA-388
section 12.2 lets a run take any brush, and section 13.3's `VisualBrush` is a tile: a `Canvas`, a
`Viewbox` whose corners "are mapped to the corners of the viewport", repeated by section 13.4.2.2's
`Tile` "such that the right edge of each tile abuts the left edge of the next".

## The reading

The two tilings agree where a brush is built as follows, and the clauses decide each choice:

1. **The lattice.** §8.7.3.1 replicates the cell "at fixed horizontal and vertical intervals";
   `Transform` is the pattern matrix (after `Interpreter::lattice`'s Table 74 snap for codes 1 and
   3) carried into the run's space, and `Viewbox` = `Viewport` = `(x0, y0, |XStep|, |YStep|)` in
   pattern space, a negative step naming the same lattice. Section 18.7.3's running placement delta
   [M11.9] is code 2's "spacing ... may vary by as much as 1 device pixel"; codes 1 and 3 are
   already snapped by the interpretation, so the consumer's delta is then zero.
2. **The cell and its `/BBox`.** "These boundaries shall be used to clip the pattern cell": the
   `Visual` is a `Canvas` clipped to `/BBox`. A step larger than the box leaves the rest of the tile
   transparent, as section 13.4 says a brush's background is. A step smaller than the box (cells
   that overlap) needs the neighbour copies whose box meets the viewbox drawn inside the one
   `Visual`, each clipped to its own box; §8.7.3.1 makes that admissible — "The order in which
   individual tiles ... are painted is unspecified and unpredictable".
3. **Colour.** A coloured cell (§8.7.3.2) carries its own colours; an uncoloured one (§8.7.3.3,
   `PaintType` 2) is "a stencil through which the current nonstroking colour shall be poured",
   which the interpretation has already resolved into the cell's marks, so the `Visual` holds them
   as written.
4. **Transparency.** Section 18.7.4 renders each tile to "a temporary work canvas" blended pixel by
   pixel, which is the per-tile group; with tiles abutting, it differs from §8.7.3.1's painting of
   each copy only where copies overlap, and those are inside one `Visual` (point 2).
5. **Small tiles.** Section 18.7.1 lets a consumer average a tile "a few device pixels" across
   [S11.26] and asks a producer to "avoid producing such extreme cases" [S11.27], so a tile below a
   bound in device pixels stays its tiles; the bound is the building round's to derive.

## Decision

**Not built here, and the reason is the list, not the brush.** `Interpreter::tile` expands a tiling
into the list as copies — "a backend never learns what a pattern is" (ADR 0028's flat list) — and
`fold_repeated_marks` then drops the subpaths another cell states and the box clip from the copies,
so neither the cell nor the lattice can be read back from the list a print job is handed; recovering
them from the copies would be reverse engineering, not a construction. The construction needs the
interpretation to say what it expanded, beside `GlyphMark` and `ImageMark` in `pdf_render::provenance`
and under `Purpose::Print` alone: the command range the tiling wrote, the cell's own commands before
folding, the step and matrix `lattice` placed, `/BBox`, and the region (a glyph's outline `Arc` and
transform). That is a public type in `pdf-render`, recorded in `pdf-model`, and its gates are every
crate of the workspace; this round owns `print-job`'s markup, and its machine is at its memory cap.

Until then the fallback stands and is named: the tiles under the glyph's clip, counted
`NotAGlyphFill`, the text absent from the printed page's text and said in the job's report.
