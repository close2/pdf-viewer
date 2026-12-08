# 5229 — A mark costs the pixels it can reach, and not its bounding box

Status: **accepted**. ISO 32000-2 §10.7.4 (the area construction, unchanged); `CLAUDE.md`
principles 2 and 3; ADRs 1082 (the area converter), 2058, 2116 (the coverage buffer), 5174 (the
demand bound rejected, whose "what would change this" this answers in part).

## Context

Round 2621 left four first pages that draw for minutes on the processor. Profiled with `perf record`
on `render_at` (release, CPU backend):

| page | scale | where the time went |
|---|---|---|
| `poppler-23773-1` | 0.25 | `area` accumulator row walks 33%, `scan::mask_fill` 23%, the masked `fill_rect` 22%, `memset` 8% |
| `GHOSTSCRIPT-695040-0.zip-99` | 0.1 | `mask_fill` 45%, row walks 10%, the masked `fill_rect` ~20% |
| `evince-1013-0` | 1 | `memmove` 19%, `mask_fill` 11%, the library's converter |
| `poppler-490-0` | 0.25 | `area::union::Union::settle_as` 79% |

The first three share one shape. A mark measured as area (ADR 1082) is drawn through a coverage
buffer (ADR 2116), and every step was laid over the mark's **bounding box**: the accumulator was
cleared over `(width + 1) × height` cells, its prefix sums read every cell of every row, the
overlap check walked every row whole, and `scan::intersected` cleared, composed and drew through
the mask over the whole box. A thin diagonal's box grows as the square of its length while the
pixels it covers grow as its length — a line across a 1000-pixel square touches a few thousand
cells and paid for a million. `poppler-23773-1` is 15 694 stroked 8000-unit circles; the others are
page-crossing strokes.

## Decision

The work is laid over what the mark can reach.

- **The accumulator keeps a window per row** — the first and last column a deposit landed on
  (`area::Window`). Before it a row's running sum is zero; past it the sum is the row's total, which
  a closed boundary brings back to zero. Reading off, the overlap check and the closure check walk
  the window and state the columns past it from that total, which is the value those columns held,
  so no level changes. The cells are kept zero between marks — every `Accumulator` returns what it
  deposited to zero when dropped — so a mark no longer clears a box it may not touch.
- **`scan::intersected` draws over bands** (`scan::banded`): the reach cut into 16-row bands, each
  held to the columns the path can reach in its rows, grown by one row and one column as the reach
  is. A point inside a closed boundary has the boundary on both sides on its own row, so the
  boundary's extremes bound the covered pixels; a curve contributes the lines between every pair of
  its control points, which contain its convex hull. Each band is a rectangle cleared, composed and
  drawn exactly as the reach was; a mark one band tall is drawn over its reach as before.

## Measured

Release `render_at`, first page, the same machine, load 25–40 (four rounds and their builds ran
beside it); before is main's binary:

| page | scale | before | after |
|---|---|---|---|
| `poppler-23773-1` | 0.25 | 83.6 s | 7.8 s |
| `evince-1013-0` | 1 | 24.1 s | 16.8 s |
| `GHOSTSCRIPT-695040-0.zip-99` | 0.1 | 57.1 s | 52.0 s |
| `GHOSTSCRIPT-695040-0.zip-19` | 1 | 0.58 s | 0.66 s |
| `poppler-490-0` | 0.25 | > 150 s | > 150 s |

The PNGs of the witness, `zip-19` and `evince-1013-0` are byte-identical before and after.
`area::tests::a_thin_diagonal_costs_its_touched_cells_and_not_its_box` and
`scan::tests::a_thin_diagonal_is_drawn_over_bands_and_not_its_box` count the work (cells walked,
pixels drawn); each fails with the old behaviour planted (998 998 cells for 1000 rows; the whole
box drawn) and passes here. `a_curves_bands_hold_every_pixel_it_marks` holds the bands to every
pixel `tiny-skia`'s converter marks for two curved outlines under a rotation.

## What this does not settle

- **The witness's work is real.** At a twentieth scale its page is 159 × 123 pixels and it still
  takes about 20 s: 25 610 strokes whose device width covers the sheet, each composited over it.
  What principle 3 owes it is a budget spent where the work is done, its constant from a census
  timed on both sides — not this ADR.
- **`poppler-490-0` is another cost**: 262 marks in the first minute, each a union of 10 000 to
  17 000 contours, 0.2 to 2.2 s apiece in the union's starting rays — one ray across the grid for
  every contour no walk reaches, which `UNION_WORK` does not count. A per-mark count would bound
  one mark and not the page; a sweep that seeds every contour in one pass is the fix to argue.
