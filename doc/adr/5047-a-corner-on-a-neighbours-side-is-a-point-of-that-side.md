# 5047 — A corner on a neighbour's side is a point of that side

Session 2605. Status: **accepted**. Closes ADR 4967's consequence on T-junctions; ADR 4878.
ECMA-388 sections 10.2, 18.1.4, 18.1.7; ISO 32000-2 §8.7.4.5.5 to §8.7.4.5.8.

## Context

ADR 4967 made two triangles that share a side state it by the same points. Triangles that meet
along part of a side — a corner of one on another's side, as patches tessellated at different
fineness meet — still did not: the coarse triangle stated its side through its own crossings, the
fine ones theirs through their corner, and on the aliased canvas a pixel centre between them was
neither's. `meshes.rs`' `a_corner_on_a_neighbours_side_shares_the_points_that_side_is_cut_at`
read two pixels of paper before this.

## Decision

1. **Found by walking.** After the bands are planned, every side is walked from its ends along the
   sides that leave them; a corner reached that lies on the side is recorded as a point the side is
   cut at, and the walk goes on from it, so a chain of pieces along a side is found end to end and
   no corner is compared with a side it does not reach.
2. **On the side** is within one ten-thousandth of the side's length of its line, strictly between
   its ends. The clause states no tolerance; this is a choice, wide enough for the ulps two
   tessellations of one straight boundary place a point apart by and far below a job pixel.
3. **The points are exchanged.** Each piece between consecutive points that is a triangle's side
   gives its crossings to the side, and takes the side's crossings that fall within it, so the
   coarse and the fine triangles meet at the same end-points, section 18.1.7's condition [S11.5].

## Consequences

A side carries more points, under Table 18–1's per-geometry bound as before. Corners of a curved
boundary tessellated finer lie off the coarse chord and are not joined: the oracle draws that
sliver too, and check 3's read-back is where a pixel of it would show.
