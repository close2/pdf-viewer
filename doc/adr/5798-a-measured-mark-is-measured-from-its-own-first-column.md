# 5798 — A measured mark is measured from its own first column on the page

Status: **accepted**. ISO 32000-2 §10.7.4 (pixel boundaries fall on integer device coordinates);
`CLAUDE.md` principles 2 and 5; ADRs 1082 (the measure), 1837 (the suspicion of overlap asked of
the mark's own rows), 2133 (the page's grid), 5229 (a row's window).

## Context

`evince-1013-0.pdf` at 1:1, its 68 002 × 726 window at (27 202, 208): 12 pixels a level off the
page drawn whole, all inside the window, none at a strip's cut. Bisected over the display list
(prefix against window), the first differing command is one stroke a unit wide curving across
21 000 device pixels while it climbs a few rows; drawn alone, one pixel 560 columns inside the
window. The window whose left edge does not cut the stroke held the page's pixels.

`crate::area` states a row's coverage as a running `f32` sum of cell differences from the region's
first column, and the region was clamped to the surface: on a window cut through such a stroke the
sum began at the window's edge, not the mark's, and the crossing the edge cut was split there, its
share in the window spread by `shadow` over the clipped ends. Each is the same number in exact
arithmetic and a different `f32` rounding — a level, where a coverage lies at a half.

## Decision

- **The region's first column is the mark's own on the page** (clamped to the page's column 0, which
  every surface shares), not the surface's: the columns left of the surface are accumulated and
  summed in the order the page sums them, and never written (`Region::hidden`).
- **A crossing past the region's right edge is not split**: it is spread by its own two ends, and
  the share of the columns past the edge lands on the fold column, which no pixel reads. The left
  split is kept; the region's left edge is now only ever the page's.

Rows were already the page's (ADR 1837's rows, and a row's crossings evaluated at device height),
so strips do not change; a window, and any surface whose corner is not on the page's left edge,
does.

## Cost

Instructions per draw, callgrind as ADR 5797, ISO 32000-2 page 101 at 150 dpi anti-aliased,
main | this change: whole page 442.3 M | 445.9 M (+0.8%), a 600 × 500 window at (400, 300)
93.7 M | 94.6 M (+1.0%). A mark a surface cuts on its left costs the columns between its own first
column and the surface's, bounded by `MEASURED_LIMIT`; that is what the window's percent is, and the
whole page's is the same for the surfaces a page draws whose corner is not at its left edge.

## Evidence

`render-cpu/tests/all/a_curve_far_along_the_page.rs` (the stroke, four windows): before, two
windows a pixel each; after, none. `evince-1013-0.pdf` at 1:1: the window 12 → 0, strips and the
other windows 0 → 0. `poppler-57-0.pdf`'s 4 window pixels at 0.25 are another cause (record 2699).
