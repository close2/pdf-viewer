# 5031 — A path filled with a tiling prints as the path under a tiled brush

Session 2603. Status: **accepted**. Extends ADR 4981 from glyphs to every path's fill; keeps ADRs
4982 and 4983. ISO 32000-2 §8.5.3.3, §8.7.3.1; ECMA-388 sections 13.3, 13.4 and 18.7.

## Context

ADR 4981 recorded what a tiling expanded for a glyph's fill alone and said the record would serve
other fills too. A path filled with a tiling still printed as every copy of its cell, which costs
section 18.2's element count on a hatched area and states the pattern as nothing a consumer can
recognise.

## Decision

1. **The record.** `pdf_render::TiledFill` — the path's shared outline, its transform, its rule and
   the `TilingMark` — on `Interpretation::tiled_fills` and `viewer_core::PrintPage::tiled_fills`,
   handed to the writer as `PageToWrite::tiled_fills`. A path's fill sets the same flag a glyph's
   does, under `Purpose::Print` alone, and takes the record after `tile`.
2. **Not inside a cell.** A path filled inside another tiling's cell records nothing
   (`tiling_cells_running`): its commands are the cell's, which the enclosing tiling copies and
   folds after the record would be taken.
3. **The writer.** `print-job`'s table of tiled regions holds glyphs and paths in the order of their
   first tile command, and both pass ADR 4981 point 2's check. A path is its outline under its own
   rule filled with the brush, with no run; one under ADR 4982's bound keeps its tiles and is not
   counted as a glyph kept as paths. A page the brushes take past section 18.2's count is written
   again with its tiles, as before.
4. **Strokes stay tiles.** A stroke's region is a shape mask, not a clip, so a tiled stroke (a
   path's or a glyph's) is masked tiles which point 2's check refuses; a brush for it is
   `Path.Stroke`'s, with the stroke's own parameters, and is left to a round that records it.

## Consequences

`print-job`'s `tiled_fills` (two failed first, without the table), `pdf-model`'s
`print_tiled_fills` and `viewer-core`'s `a_path_filled_with_a_tiling_prints_as_the_path_under_its_brush`;
CI's `tiling-fill` row prints one (ADR 5029). The confined protocol carries none of these, and a confined print keeps the tiles.
