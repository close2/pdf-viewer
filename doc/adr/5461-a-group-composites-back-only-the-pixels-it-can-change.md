# 5461 — A group composites back only the pixels it can change

Status: **accepted**. ISO 32000-2 §11.4.4 and §11.4.5 (a group's result composited onto its
backdrop, unchanged), §8.5.4 (the group's clip); `CLAUDE.md` principles 2 and 4; ADRs 0219 and 2132
(a surface's corner and the page's grid), 0328 (the backdrop copied over the band only), 5365 (its
left half), 5405 (the group's charge).

## Context

`poppler-57-0.pdf` at 1:1 after ADR 5365, profiled with the release `render_at` (`perf`, main at
`d665de280`): `blend::composite` 16.5%, `memset` 12.4%, `tiny-skia`'s `gather` 10.5% and
`source_over` 5.0% — 44% of the draw spent bringing back the buffers of its 978 transparency groups,
each a band the width of the sheet, composited back whole for a group whose elements reach a few
columns of it. ADR 5405 charged each group that band and named the cost.

## Decision

**The elements are drawn as before; what comes back is the group's window.** `groups::group_window`
measures the rectangle the elements can mark (`surface::marks_extent`, the extents every cull reads,
with `Band::covering`'s pixel of margin), within the band and the columns the group's clip admits.
The band's pixels, the buffer's and the mask's are cut to it, composited by the same per-pixel
function the band would have been (`groups::composite_back`: `blend::interpolate`, the computed
modes' layer and `blend::composite`, or `draw_pixmap`), and put back. A group whose window is empty
is not drawn; one whose window is the band is composited across it as before. The group is charged
its window.

- **Exact, with no departure.** Outside the window every route leaves a pixel as it found it: a
  transparent source under an Over-family mode, Destination-Out or Plus is the backdrop,
  `blend::composite` skips a zero alpha, and `blend::interpolate` skips a pixel whose buffer is the
  page. Inside it each pixel is computed from the same three values.
- **Rejected: drawing the group on a window of its own.** A `Surface::showing` window with a mask
  cache of its own was built first and cost the same time, but its clips are converted again on the
  window, and an edge cut at a surface's first row is measured differently from the same edge uncut:
  `poppler-57-0` at 0.25 differed by a level in two pixels. That inexactness is main's own — a
  one-row `rasterize_window` of the page differs from the page drawn whole in 175 pixels, and the
  first command it comes from is a white polygon fill (command 2864) — and it is left owed below.

## Measured

- `a_groups_buffer_is_held_to_the_pixels_it_can_change` (140 one-square groups on a 2000-pixel sheet)
  **failed first**: 87 859 348 pixels, 146 sheets; it now spends under a sheet more than its marks.
  `a_group_drawn_on_its_window_is_the_group_drawn_across_the_surface` holds seven constructions
  (isolated Normal, Multiply, Hue; non-isolated Normal and Multiply; clipped; nested) byte-equal to
  the band composited whole on a page, a strip and a window.
- `render_at` base → this tree, PNGs byte-identical: `poppler-57-0` at 1:1 129.8 → 72.7 s (one
  sitting, loads 15 and 11), and again 152.8 → 82.0 s; at 0.25 44.8 → 45.2 s; `bug1721218_reduced`,
  `inks`, `evince-1013-0` (16.2 → 16.0 s), `GHOSTSCRIPT-695040-0.zip-19` at 0.25 identical.

## What this does not settle

- A surface's first row and first column are not yet the page's for a mark the converter cuts there:
  strips and windows of `poppler-57-0` differ from the page drawn whole by a level (ADR 2132's claim,
  on this page). Its cause is the cut, not the corner.
- The buffer is still allocated across the surface, so `memset` remains; a buffer reused between
  groups and cleared over its window would take that too.
