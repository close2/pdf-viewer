# 5029 — Windows prints tiling text and a tiled ring in CI

Session 2603. Status: **accepted**. Builds ADRs 4981 and 5031; keeps ADRs 4747 and 4898's readings.
ECMA-388 sections 12.1, 13.3 and 13.4.

## Context

ADR 4981 writes a glyph filled with a tiling pattern as its outline under the cell's tiled
`VisualBrush` beside ADR 4898's trace run, and nothing had printed one through a real consumer.
ADR 4898 learnt from CI that "Microsoft Print to PDF" drops a run with no `Fill`; a brush the driver
might drop in the same way is a question only a print answers.

## Decision

1. `print-windows`' fixtures gain `tiling_text()`: `TILING_LINE` at 36 points in Helvetica under a
   `PaintType` 1, `TilingType` 1 cell whose `/BBox` is its six-point step, inked throughout so that
   every point of each glyph's interior is ink.
2. CI's `print-windows` job prints it as the `tiling-text` row, held to the two readings the
   `pattern-text` row is: the line `found true` in the printed text, and at least `INK_KEPT` (half)
   of the original's inked pixels printed inked (`printed_check` with the line).
3. `tiling_fill()`, a ring under `f*` filled with the same kind of cell, turned by its `/Matrix`, is
   the `tiling-fill` row (ADR 5031), held to check 3's similarity.
4. A Linux dry-run test of each (`quorra_print`) holds the package to no fallback region, the
   tiling-text page's runs to the line's text.

## Consequences

A `found false` on `tiling-text` says the driver drops the trace under a brush as well, which ADR
4898's consequence already names; ink lost with the line found says the brush itself did not print,
and the glyphs would then keep their tiles until a construction the driver prints is found.
