# 2597 — Tiling-pattern text prints as text under a tiled brush

2026-12-07, `pdf-viewer-lane4`, branch `round-2597` on rounds 2587 to 2595. Builds ADR 4837 (the
owner's word: text must never go missing from what we print).

- **The record** (ADR 4981): `pdf_render::TilingMark` on `GlyphMark::tiling` — the tiles' command
  range, the region's clip, the cell after `settle_cell_box` and before `fold_repeated_marks`, the
  matrix and steps `lattice` placed, the site and `/BBox`. A glyph's fill sets a flag under
  `Purpose::Print` that the next `tile` takes; the screen path pays one comparison a tiled glyph
  and snapshots nothing (`print_tiling_marks`: a viewed page marks nothing and its list equals the
  printed one). The confined protocol reads `None`.
- **The brush**: the glyph's outline as a `<Path>` filled by a `VisualBrush`, `Viewbox` =
  `Viewport` = the cell from `/BBox`'s corner, `TileMode="Tile"`, one canvas a copy whose box meets
  the tile, chains written from below the region; the text in ADR 4898's trace run. Checked
  against the list first; a page brushes take past section 18.2 is written again with its tiles.
- **The bound** (ADR 4982): two device pixels across; below it the tiles stay (`TileUnderTheBound`).
- **The read-back** (ADR 4983): `xps::read` reads a tiled brush and a canvas `RenderTransform`. A
  brush cannot cross bit for bit: with the oracle's colours and transforms put back the read-back
  was identical, with the reader's own placements a few hundred edge pixels moved a level and,
  with the colours, some two. Placements are now multiplied in `f64` (axis-aligned lattices then
  read back exactly) and `check::PLACED_BOUND` = 2 is derived for brush-placed pages.
- Tests: `print-job` `tiled_glyphs` (four failed first, 0 of 5 glyphs in runs), `viewer-core`
  `print_tiling_text` (codes 1 to 3, `PaintType` 2, overlap, gaps), `pdf-model` `print_tiling_marks`.
- `pattern-text` (CI) is a *shading* pattern: its run stays ADR 4898's trace, still needed.

**Gates.** Over `pdf-render pdf-model print-job viewer-confined viewer-core`: fmt 0, workspace
clippy `-D warnings --all-targets` 0, the gnu lint 0, worker bins 0, rustdoc private 0, fuzz 0;
nextest 5 349 of 5 349 (with render-cpu, render-raster, print-windows); conformance 0 after this;
launch 0 (49 figures banded, 0 outside).

## Trap

A brush's tile is the cell carried through four maps and back, and an ulp there moves an edge
pixel a level: put the oracle's transforms back into the read-back to tell placement from
construction before reading a two-level pixel as a defect.

## Left

A Windows CI row printing a tiling-text fixture; the confined protocol carrying `TilingMark`;
tilings filling paths other than glyphs; a probe of a run whose `Fill` is the visual brush.
