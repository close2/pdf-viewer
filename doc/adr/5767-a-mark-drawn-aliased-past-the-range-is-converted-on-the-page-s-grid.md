# 5767 — A mark drawn aliased past the range is converted on the page's grid

Status: **accepted**. ISO 32000-2 §10.7.4 (pixel boundaries fall on integer device coordinates),
§8.5.3.3 (fill rules); `CLAUDE.md` principles 4 and 5; ADRs 0269 and 2058 (the range, and the
aliased draw past it), 2133 and 2166 (the range is asked of the page's grid), 5565 and 5701 (the
hairline's construction, which left this owed).

## Context

A mark neither `tiny-skia`'s anti-aliased converter (its 8191-pixel range) nor `crate::area`
(`MEASURED_LIMIT`, 32 767) reaches is drawn by the library's aliased converter: on a page wider or
taller than 32 767 device pixels, every mark on its far side. `evince-1013-0.pdf` at 1:1 is 136 005
pixels wide, and drawn in three strips it differed from the page drawn whole by 7 203 pixels, 6 806
of them 0 against 255, from six rows above to thirty below each cut. Record 2687 found why: the
library's edge clipper chops an edge that crosses a surface's first row at that row, and its
fixed-point walk then steps from the chop rather than from the edge's own top, so the column an
edge crosses a row at depends on where the surface began. §10.7.4 identifies a pixel by its device
coordinates alone, so a strip owes each pixel what the page drawn whole has there.

## Options

1. **A scratch surface from the mark's first row** — the hairline's construction (ADR 5565). It
   keeps the library's arithmetic, but a mark past the range is by definition one more than 8 191
   pixels across, a scratch surface for it is as large as the mark, and the library tiles any
   surface past 8 191 with tiles of its own whose edges chop the same way.
2. **An aliased converter of this crate's own** whose crossings are computed from the page's
   vertices. Chosen.

## Decision

`scan::aliased` maps the path by the page's matrix (`Place::grid`) and flattens it there in `f64`,
a curve into a number of chords fixed by its control polygon on the page (tolerance an eighth of a
pixel, at most 4 096), every subpath closed as a fill closes it. A pixel `(i, j)` is painted where
its centre `(i + ½, j + ½)` lies inside under the mark's fill rule, each edge counted over the
half-open span of rows `[top, bottom)` and its crossing computed from its two stated ends alone, so
**each row's crossings are a function of the page's vertices and the row's number**; only the
surface's corner, a whole number of pixels, is taken off at the end. Rows with the same pixels are
merged into rectangles and painted by one aliased `fill_path` of whole-pixel rectangles under no
matrix, the shader moved first as `fill_path` moves it (trap 2); a clip's mask is written at full
coverage. It is taken exactly where the range withdrew anti-aliasing the mark asked for — `fill`,
`fill_rectangles` past the range on the grid, `stroke` (the library's own dasher and stroker, then
this conversion of the outline; a width of zero stays the library's hairline), and `mask_fill` — and
not where the whole render was asked for without anti-aliasing, which this round leaves as it was.

**Centre sampling is not new**: it is the aliased converter's rule as before, so this changes where
the crossings are computed, not what is sampled, and it stays inside §10.7.4's departure (1). The
clause's own aliased rule — paint every pixel the shape meets — would be a change to that decision,
and is not taken here.

## Evidence

`render-cpu/tests/all/aliased_past_the_range.rs` (a 40 000 × 48 page: polygons under both rules, a
curve, a stroke, a clip): before, 12 of 12 strip divisions and 18 of 18 windows differed from the
page drawn whole; after, none. `evince-1013-0.pdf` at 1:1: see record 2695.
