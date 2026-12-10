# 5983 — A rectangle cut to a column by a surface's edge is drawn with a column beyond it

Session 2722. Status: **accepted**.
Context: ISO 32000-2 §10.7.4; ADR 2084 (the rows beyond a surface's edge), ADR 2132 (a window is
the page's pixels), ADR 1930 (windows), records 2670 to 2713 (`poppler-57-0`'s window pixels).

## Context

`poppler-57-0.pdf`'s first page at 0.25 drew a window of itself a level from the page at the
window's first column. `pdf-model/examples/window_probe.rs` — whole page, or a wider window,
against the window, with the display list bisected and then reduced chunk by chunk, the black list
of the four-component page trimmed with the chromatic one — took 562 896 commands to two: the map
frame's white rectangle, right edge at device x 210.4725, and a polygon crossing that edge under a
clip of the same rectangle. One black rectangle with that edge is enough: column 210 is 134 on the
page and 135 in a window from 210. `tiny-skia`'s rectangle converter clips the rectangle to the
surface and, with one column left inside, takes the narrow branch that states it from the clipped
edge — the column analogue of the one-row branch ADR 2084 measured.

## Decision

`scan/surface_edge.rs` keeps ADR 2084's construction and states it for both axes: where a
surface's edge leaves a rectangle two columns or fewer (or two rows or fewer), the pixels the
rectangle reaches are copied into a scratch surface with a column (a row) beyond each such edge,
the rectangle is drawn there unclipped on that axis, and the pixels are copied back. An axis the
edge leaves many of is copied as it stands, as before.

## Consequences

- **Failed first**: `tests/all/a_clip_edge_in_a_window_s_first_column.rs` — the two commands (one
  pixel), and one rectangle reaching out of windows on each side (5 and 24 pixels). After, none,
  and `render-cpu`'s 314 tests pass.
- A page drawn whole meets the same branch where a rectangle crosses the page's own left or right
  edge with a column or two inside, so its first and last columns move by a level there; the
  raster golden walk is the measure.
- The scratch surface is the rectangle's reached pixels plus one row or column, drawn only for a
  rectangle the edge leaves few of; no hot path is otherwise touched.
