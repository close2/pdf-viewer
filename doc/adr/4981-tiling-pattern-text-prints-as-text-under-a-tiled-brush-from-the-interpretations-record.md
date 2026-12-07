# 4981 — Tiling-pattern text prints as text under a tiled brush, from the interpretation's record

Session 2597. Status: **accepted**. Builds ADR 4837; keeps ADRs 4877 and 4898's trace run. ADRs
0028, 0430, 4422, 4746, 4838; ISO 32000-2 §8.7.2, §8.7.3.1 to §8.7.3.3; ECMA-388 sections 12.1,
13.3, 13.4, 18.7.

## Context

ADR 4837 declined the brush because `Interpreter::tile` expands a tiling into copies and
`fold_repeated_marks` rewrites them, so the list a print job is handed no longer states the cell or
the lattice; it named the record that would: beside `GlyphMark` in `pdf_render::provenance`, under
`Purpose::Print` alone.

## Decision

1. **The record.** `pdf_render::TilingMark`: the top-level command range the tiling wrote, the
   clip `tile` made of the region, the cell's commands as drawn once at the first site — after
   `settle_cell_box` (a `/BBox` that cuts nothing is taken off, as every copy has it) and before
   `fold_repeated_marks` — the matrix and steps `lattice` placed, that site, and `/BBox`. It rides
   on the glyph's own mark as `GlyphMark::tiling`, because the region *is* that mark's outline
   and transform; stating them twice would let them disagree. A glyph's fill sets a flag under
   `Purpose::Print` that the next `tile` takes, so a tiling inside the cell records nothing and
   `Purpose::View` never snapshots. `viewer-confined`'s protocol does not carry the record (it
   reads `None`), so a confined print keeps the tiles and says so as before.
2. **The check before the brush.** `print-job` takes a record only where the list still holds what
   it says: the range non-empty and after the previous glyph's, every command in it inside the
   region's clip and unmasked, and every cell command (into groups) inside it, its chain below the
   region writable, and classified as markup at three canvases' depth. Anything else keeps the
   tiles, counted `NotAGlyphFill` as before.
3. **The element.** The glyph's outline is a `<Path>` under its own transform, filled with a
   `VisualBrush`: `Viewbox` = `Viewport` = `(x0, y0, |XStep|, |YStep|)` from `/BBox`'s corner,
   `TileMode="Tile"`, `Transform` the matrix into the glyph's space; its `Visual` holds one canvas
   per copy whose box meets the viewbox (ADR 4837 point 2), each the cell's commands with their
   clip chains written from below the region (`classify::links_within`). The run beside it is the
   trace of ADRs 4877 and 4898, joined across the line as a shaded glyph's is: Windows printed a
   run's text and none of its gradient brush (CI run 47771875350), and nothing says it treats a
   visual brush better, so the run carries the text and the path carries the paint.
4. **Wide placement.** Every map a tile is placed by is multiplied in `f64` and rounded once
   (`tiles::then_wide`), in the writer and in the reader, because the cell goes through four maps
   and back; ADR 4983 has what is left.
5. **The element count.** A page that brushes take past section 18.2's count is written again
   with its tiles, as before this ADR, before its meshes are given up.
6. **The reader.** `xps::read` reads a tiled brush as section 13.4.2.2's `Tile`: the path's region a
   clip, each tile the visual moved by whole viewports, clipped to its viewport unless the visual
   lies inside it (as the oracle states no `/BBox` that cuts nothing), and a canvas's
   `RenderTransform` composed into what it holds.

## Consequences

A page with tiling-pattern text keeps the text in the printed package (`viewer-core`'s
`print_tiling_text`, `print-job`'s `tiled_glyphs`). The trace run stays needed for the same reason
it was built. Tilings that are not glyph fills keep their tiles; the record would serve them too.
