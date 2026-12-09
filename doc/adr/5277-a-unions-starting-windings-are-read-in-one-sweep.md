# 5277 — A union's starting windings are read in one sweep, and not by a ray each

Status: **accepted**. ISO 32000-2 §8.5.3.3.2 (the non-zero winding rule) and §10.7.4 (the area
construction, unchanged); `CLAUDE.md` principles 2 and 3; ADRs 2122 (the union's boundary), 2281
(twins and the vertical ray), 5229 (whose "what this does not settle" named this).

## Context

`poppler-490-0`'s first page did not finish in 150 s at a quarter scale, 79% of it in
`area::union::Union::settle_as` (ADR 5229). Its marks are unions of 10 000 to 17 000 contours that
cross almost nothing. A walk round a contour starts from a winding known from somewhere: a
crossing with a contour already walked, or, for the first contour of a cluster that crosses nothing
walked, a horizontal ray from the mark's nearer side to a point on one of its edges. Each such ray
looked at every chunk filed in every cell between the point and the mark's side, so a mark of `n`
contours in a row paid for `n²/4` of them: round 2628's probe counted up to 20 million edges
examined for one mark of 10 044 contours, 0.25 s, and the page has hundreds of such marks.
`UNION_WORK` does not count this work, and a per-mark count of it would bound one mark and not the
page.

## Decision

Every starting winding of a mark is read in one sweep, `Union::plan_entries`, before any walk.

- **Which contours need a ray depends on no winding.** A walk enters a contour across a crossing
  wherever the crossing is separated from its neighbours on both edges (`Union::enters_across`,
  the structural half of what `enter_across` already asked). So the contours a ray must start are
  the first of each cluster joined by such crossings, in the order `settle_as` meets them, and they
  are found from the crossings alone. The walks then run exactly as before, each seed taking its
  planned entry.
- **The point on each seed is the one the ray would have read at**: the first of the edge's
  midpoint, quarters, eighths … through which no other edge passes, on the first upright edge that
  has one. Every edge through a point has a box that holds it, so its chunk is filed under the
  point's own cell, and that cell is the only one asked.
- **The winding at a moved point does not depend on the ray's side.** Every site the predicates
  ask about is moved by its own infinitesimal (the simulation of simplicity), the moved point lies
  off every edge, and every ray to it from outside the mark crosses the edges round it as often net.
  So every ray is taken from the left, and the edges fall in three kinds by their boxes: wholly left
  of the point and spanning its row strictly — crossed with no tie, adding the weight where the edge
  runs down and taking it where it runs up, summed by a Fenwick tree of the spanning edges' right
  ends as the sweep passes each edge's top and bottom; holding the point — asked exactly, from the
  point's cell; wholly left with an end on the ray's row — asked exactly, from a list of the ends by
  row. No other edge meets the ray.
- A horizontal edge's vertical ray (ADR 2281) is the rare fallback and keeps its own walk across
  the grid.

`Union::ray_work` counts what the starting windings cost — edges examined and sums taken.

## Measured

`a_row_of_squares_reads_its_starting_windings_in_one_sweep`: a thousand squares in a row, 4000 edges.
With the old rays planted and counted the same way it examined 1 002 000 edges and failed; the sweep
is held under eight looks an edge. `the_sweep_reads_the_winding_a_ray_from_either_side_reads` holds
every point a walk could start from, on 24 marks of triangles and rectangles on a quarter-pixel grid
(vertices on one another's edges and rows), to the sum a brute-force ray from the left and from the
right reads over every edge with the same predicates.

Release `render_at`, first page, round 2628's binary against this one, PNGs compared; three other
rounds and their builds ran beside every timing:

| page | scale | 2628 | this | PNG |
|---|---|---|---|---|
| `poppler-490-0` | 0.25 | 823.0 s | 188.9 s | identical |
| `poppler-23773-1` | 0.25 | 7.0 s | 6.2 s | identical |
| `evince-1013-0` | 1 | 24.0 s | 22.8 s | identical |
| `GHOSTSCRIPT-695040-0.zip-99` | 0.1 | 71.5 s | 87.1 s | identical |
| `GHOSTSCRIPT-695040-0.zip-19` | 1 | 0.69 s | 0.79 s | identical |
| `inks.pdf` | 1 | 69 ms | 75 ms | identical |

`poppler-490-0`'s two ran side by side at load 42 to 55; the others ran one after the other at load
45 to 78, so their differences of a tenth are the machine's. What is left of `poppler-490-0`'s time is
spread: the union, its sweep's sorts included, is about a quarter, and stroking, the accumulator and
the masked fills the rest.

## Consequences

- A mark of many disjoint contours costs its edges a logarithm each to seed, where it cost a share
  of the mark's width each.
- The plan is a second pass over the crossings, linear in them; a mark that crosses itself
  everywhere has one seed and pays nothing more.
- The ray from the nearer side, `Side::Left` and `Side::Right`, and `Grid::right` are gone.

## What would change this

A mark whose upright edges all pass through other edges at every tried point would put its seeds
on the vertical fallback, which still crosses the grid; a corpus page spending its time there would
want the same sweep turned on its side.
