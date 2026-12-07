# 4967 — A mesh's neighbouring triangles share the points their side is cut at

Session 2595. Status: **accepted**. Closes ADR 4878's consequence on T-junctions; ADRs 4702, 4846,
4848. ECMA-388 sections 10.2, 18.1.4, 18.1.7, 18.2; ISO 32000-2 §8.7.4.5.5.

## Context

ADR 4846 cuts a three-coloured triangle into bands; ADR 4878 point 4 computes each band's crossing
of a side once from the triangle's corners, so two bands of one triangle share it to the bit. Two
*triangles* sharing a side did not: the banded one stated the side as a chain of its crossings, its
neighbour as one segment, or as a chain of its own. Section 18.1.7 asks for no gap only between
shapes "that share the same device coordinates for the end-points" [S11.5], and on the aliased
canvas (section 18.1.4 [S11.3], a pixel is turned on where its centre is covered) a centre between
the segment and a crossing a unit in the last place off it is neither's. `meshes.rs`'
`neighbouring_triangles_share_the_points_their_side_is_cut_at` — twenty-four squares, each a
banded triangle and a grey one, corners on job pixel centres — read 33 pixels of paper along the
diagonals before this.

## Decision

1. **Plan, then write.** Every triangle's bands are planned before any is written, and each band
   edge's crossing of a side is recorded against the side, named by its two corners in a fixed
   order and computed from them in that order, so the triangle on either side computes or reads the
   same point.
2. **Every polygon running along a side states every point the side was cut at**, between its own
   two points there, in order: a band, a solid triangle and a gradient triangle alike. The shared
   side is then the same chain of end-points in both shapes, which is [S11.5]'s condition exactly.
3. **The cost** is points, not elements: a neighbour of a banded triangle carries its crossings. A
   polygon past Table 18–1's 100 000 points a geometry makes the mesh its region; a mesh whose
   planned bands pass the page's count is refused before any is written.

## Consequences

The read-back's fan (ADR 4848) takes the extra points as triangles of no area. Two meshes, or a
mesh and another path, still meet where their geometry says. Triangles that meet along part of a
side only — a corner of one on another's side, as neighbouring patches tessellated at different
fineness may — are not matched: [S11.5] does not cover them, and check 3's read-back is where such a
pixel would show.
