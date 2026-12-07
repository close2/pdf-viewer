# 4847 — A function-based shading stays the region, because the oracle's grid is eight bits

Session 2580. Status: **accepted**. Keeps ADR 4701's decision for §8.7.4.5.2 with a different reason
after building and measuring a construction; ADRs 4448, 4509, 4845.

## Context

§8.7.4.5.2: "The function need not be smooth or continuous", so no subdivision of the function has
a bound. But the oracle does not draw the function: `render-cpu` draws `Shading::sampled_at`'s grid,
one cell per device pixel, each cell held to its nearest level (`nearest_level`, ADR 2340), read
bilinearly between cell centres and padded at the edge. That picture is piecewise bilinear, and a
construction follows: leaves of cell centres within half the quarter level of the bilinear surface
through their corners (bilinear interpolation reproduces that surface, so the oracle's picture is
within it everywhere in the leaf), each written as bands of two-stop brushes along one axis, with
margins for the pad. Round 2580 built it, measured it against check 3, and did not merge it; this
paragraph is its specification.

## Decision

**A function-based shading stays the `Construct::Shading` region.** The construction cannot be held
to ADR 4448's one level, and the reason is derived, not measured:

- Fitted to the oracle's levels, a smooth function's cells are a staircase off any surface by up to
  half a level, so no leaf larger than one cell is within a quarter level, and the bands number the
  cells: past the element bound (the fixture of `x²` over 334 by 167 cells did).
- Fitted to the function's own values, the leaves are few, but the oracle's picture is off them by
  its cells' half level, the bands by a quarter, and the stops by section 15.2's half: 1.25 levels
  before the rasters round, two after. That passes the fixture and is not a bound.

The region is exact at the job's pixels; against the clause it is the oracle's own half level and
the raster's half, the same as the oracle's screen.

## Consequences

The trigger that reopens this is an oracle that reads a type 1 grid at more than eight bits a
channel: then the fit to the function's values gives a quarter, the stop a half, and the bound is
under one level. Until then `tests/function_shading.rs` holds the region's colours to the
function at named points.
