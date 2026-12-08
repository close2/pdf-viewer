# 5062 — A path's tiled brush is written only where asked for

Session 2607. Status: **accepted**. Suspends ADR 5031's and ADR 5045's brush route by default;
keeps ADR 4981's glyph brush. ISO 32000-2 §8.7.3.1; ECMA-388 sections 13.4 and 18.7.

## Context

CI run 47949478885 printed `tiling-fill` (an `f*` ring filled with a turned tiling, step 12.24
points, 16.33 XPS units) through Microsoft Print to PDF: structural similarity 0.865, below check
3's 0.9. Measured against the oracle at 288 dpi, the printed tiles are the oracle's tiles moved,
and the move changes across the page — from (−1, 6.5) points at the ring's upper left to (−4, 4)
at its lower right — about one part in a hundred of the distance: the driver's lattice step is not
the brush's. `tiling-text` (an axis-aligned step of 8 units) printed in place in the same run.
Our read-back reads the package within the placed bound, so the drift is the consumer's.

## Decision

`xps::Options::tiled_paths_as_brushes`, off by default and set by no command line: a path's
tiling — fill or stroke, a glyph's stroke included — keeps the oracle's tiles unless it is asked
for. A glyph's tiled fill keeps its brush and its trace run (the probe of ADR 5030 printed a run
filled with the brush with its text and none of its ink, so ADR 4981's path stays). CI's
`tiling-fill` row stays and now prints the tiles.

## Consequences

The next measurement: whether the driver rounds the tile to whole device pixels (a step of 8 units
held; 16.33 did not), by a probe printing one ring at steps of 16 and 16.33 units. If it does, a
brush whose step is whole at the driver's resolution can be taken again.
