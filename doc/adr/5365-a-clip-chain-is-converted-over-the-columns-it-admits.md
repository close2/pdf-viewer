# 5365 — A clip chain is converted over the columns it admits, and not the surface's

Status: **accepted**. ISO 32000-2 §8.5.4 and §10.7.4 (the clipping region, unchanged), §8.7.3.1
Table 74 (a tiling cell's `/BBox` clip); `CLAUDE.md` principles 2 and 3; ADRs 0219 and 2132 (a
window of a page is drawn on the page's grid), 0236 and 0656 (`MaskCache::build`'s earlier savings),
0810 (what bounds a tiling's copies).

## Context

`poppler-57-0` (an A0 InDesign sheet, 3371 × 2384 at 1:1) sat over twenty minutes in round 2634's
survey of `batch6/poppler-gitlab`. Profiled with the release `render_at` at 1:1: 69% of the time in
`scan::mask_fill` and 23% in `memset`, all of it under `MaskCache::effective → get → compose`. A
probe of `MaskCache::get` counted **61 010 chains built in two minutes, 60 981 of them distinct**,
nearly 900 000 clip identifiers on the page. They are a hatch: tiling cells turned 45°, each copy
under its own Table 74 `/BBox` clip nested in the painted path's clip — a polygon across the
sheet — and the page's rectangle. Each cell is drawn once, so its chain is built once; nothing was
evicted that would have been reused. What cost was the build itself: the whole chain, the
sheet-wide polygon included, converted across **every column of the band** — three rows of 3371
pixels for a cell two pixels across.

**What bound should have stopped it**: none counts this. `MAX_TILE_COPIES` (65 536 a tiling) and
the list's bytes bound the copies, and each copy is small; `MAX_GROUP_BLIT_PIXELS` bounds group
blits. The cost was this backend's, a copy charged the surface's width where it reaches a few
columns, so the fix is the cost and not a new refusal.

## Decision

`MaskCache::build` converts a chain over the page columns its bound reaches — the intersection of
its steps' device bounds, a pixel of margin, rounded out: the rectangle it already computed as
`admits` — and places the result in a mask as wide as the surface, zero elsewhere.

- **Exact, with no departure.** The narrowed conversion is a *window* of the page, and a window is
  drawn on the page's own grid (ADR 2132): `ToDevice` composes the corner last, a step's region is
  measured on the page's grid, and its rectangles' converter is chosen from the page's extent, so
  every column the window holds is the column the whole width writes. A column outside the bound
  lies outside some step's device bound, where that step's coverage is zero, and so is the
  intersection's — which is what the widened mask holds there.
- **Everything downstream is unchanged**: `Built` keeps a surface-wide mask, so the draw, the
  clip × soft-mask product and the cache's budget read what they read before.
- A chain whose bound reaches every column, none, or cannot be measured is converted across the
  surface as before.

## Measured

- `a_cells_clip_is_converted_over_its_own_columns_and_not_the_pages` (400 turned cells in a wedge
  across a 2000-pixel page) **failed first**: 6 592 000 pixels converted over 3296 band rows, 2000 a
  row; it now holds them to ten a row. `a_chain_converted_over_its_own_columns_is_the_chain_converted_whole`
  holds every narrowed mask to the whole-width build byte for byte on a page, a strip and a window.
- `render_at` before → after, PNGs byte-identical where both finish: `poppler-57-0` at 0.25,
  241.6 → 48.4 s; at 1:1, over 20 minutes → 190 s (load 33). `bug1721218_reduced`,
  `issue16038`, `issue12810`, `inks`, `GHOSTSCRIPT-695040-0.zip-19`, `evince-1013-0`, identical.

## What this does not settle

What remains of `poppler-57-0` at 1:1 is its 978 transparency groups: each group's buffer is a
pixmap of the whole strip (`groups::initial_backdrop`), cleared, drawn and composited, which is
`memset`, `blend::composite` and `draw_pixmap` in the profile. That is composited area, the unit of
the witness's budget (round 2634's item), and it is owed there.
