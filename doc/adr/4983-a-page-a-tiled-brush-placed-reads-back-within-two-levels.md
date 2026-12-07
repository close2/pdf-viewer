# 4983 — A page a tiled brush placed reads back within two levels

Session 2597. Status: **accepted**. Extends ADR 4448's bound; ADRs 0476, 1082, 4898, 4981.

## Context

`check::LEVEL_BOUND` is one level because "geometry crosses bit for bit" and only the colour's
two hexadecimal digits round. A tiled brush cannot cross bit for bit: the reader places each copy of
the cell through the copy's, the lattice's, the brush's and the element's maps, whose product is
the oracle's placement and whose `f32` result lands an ulp or so from it. Measured on
`print_tiling_text`'s rotated code-1 and overlapping code-2 cells: with the oracle's own colours
and the oracle's own transforms put back into the read-back list, the two drawings are identical;
with the transforms the reader computed, a few hundred edge pixels differ by one level; with the
written colours as well, some by two.

## Decision

`check::PLACED_BOUND` = 2 for a page whose marks a tiled brush placed, with
`ReadBack::within_placed_bound` and `keeps_every_placed_mark`. `render-cpu` measures coverage as
area (ADRs 0476, 1082), continuous in where a mark lies, so an ulp's move changes a pixel's exact
value by far less than a level, yet can carry it across a rounding half. With the colour's half
level `c`, the trace run's `t` (under half a level, ADR 4898) and the placement's `g` under a
level, `|round(v) − round(v + c + t + g)| ≤ 2`, never three. Placements are multiplied wide (ADR
4981 point 4) so that `g` is one rounding, not four; axis-aligned lattices then read back exactly.
Every other page keeps `LEVEL_BOUND`.
