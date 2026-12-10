# 5797 — A mark drawn aliased by request is converted on the page's grid

Status: **accepted**. ISO 32000-2 §10.7.4 (pixel boundaries fall on integer device coordinates),
§8.5.3.3 (fill rules); `CLAUDE.md` principles 2 and 5; ADR 5767 (the converter, past the range),
which left this owed.

## Context

ADR 5767 gave `scan::aliased` the marks the range withdrew anti-aliasing from, and left a render
asked for without anti-aliasing (`CpuRasterizer::with_anti_alias(false)`) on `tiny-skia`'s aliased
converter. That converter chops an edge at a surface's first row and steps from the chop, and a
window's vertices are the page's less its corner. **Premise, read first**: the page of
`aliased_past_the_range.rs` drawn 3 000 pixels wide — inside every range — with anti-aliasing off
differed from itself drawn whole in 12 of 12 strip divisions (27 to 175 pixels each) and 18 of 18
windows; the same page 40 000 wide, 12 of 12 divisions (227 to 1 021). §10.7.4 identifies a pixel
by its device coordinates alone, so each owes the page drawn whole.

## Decision

Every mark `scan` draws aliased, whether the range withdrew the anti-aliasing or none was asked, is
converted by `scan::aliased`: `fill` and `fill_stated`, `fill_rectangles`, `stroke` (a width of zero
stays the hairline, ADR 5565) and `mask_fill`. The sampling rule does not change — a pixel is
painted where its centre is inside, as the library's aliased converter painted it — so this stays
inside §10.7.4's departure (1), as ADR 5767 argued.

## Cost (principle 2's rule for a hot path)

Instructions per draw under callgrind (`RAYON_NUM_THREADS=1`, three draws less none), ISO 32000-2's
page 101 at 150 dpi, anti-aliasing off, main | this change: whole page 192.0 M | 249.1 M (+29.7%);
a 600 × 500 window at (400, 300) 39.6 M | 50.3 M (+27%). The library builds a glyph's fixed-point edges
once; the page's grid costs an `f64` flattening, a sort and one row walk per mark, and the runs are
handed back to the library as whole-pixel rectangles to blend. Two reductions were taken while
measuring it (an unstable sort of the edges, whose order inside one top decides nothing, and vectors
sized from the path): 266.6 M before them. The anti-aliased path does not take this branch.

What it buys is the page's pixels on every surface; nothing in this tree asks for an aliased render
on the launch or turn path (`with_anti_alias(false)` is called only by tests), so the cost falls on
a host that asks for it and is written here for the one that does.

## Evidence

`render-cpu/tests/all/aliased_past_the_range.rs`: the three `…_drawn_aliased_by_request` tests
failed first as above; after, none. `poppler-57-0.pdf` at 0.25 and `evince-1013-0.pdf` at 1:1 drawn
aliased, strips at three and seven and three windows each: 0 pixels.
