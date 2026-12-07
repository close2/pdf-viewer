# 4846 — A three-coloured triangle is bands across the direction its colour changes least

Session 2580. Status: **accepted**. Replaces ADR 4702 point 2's cutting by midpoints and point 4's
twelve cuts for §8.7.4.5.5 and §8.7.4.5.6; ADRs 4509, 4702, 4845.

## Context

§8.7.4.5.5 interpolates each colour component linearly within a triangle, so with three colours
each channel is its own affine function `c_k(p) = c_k(a) + g_k · (p - a)`. A linear brush states a
field that changes along one direction; three channels changing along different directions are
stated by no single brush. Summing two brushes needs a composition that adds, and section 17 has
only source-over: a constant opacity averages (so a sum of red, green and blue ramps loses
contrast, and no split keeps every layer inside `0..=1` for primaries), and an opacity mask that
varies makes the result's blend factor a ratio of affine functions, constant along rays from a
corner rather than along parallel lines. So there is no exact statement, and the question is the
cheapest bounded one. ADR 4702's cutting by midpoints halves the residual per cut but quadruples the
pieces: a triangle of primaries needed ten cuts, a million pieces, and was a region.

## Decision

1. **Bands.** The direction `u` minimising `max_k |g_k · u|` is found among the directions
   perpendicular to each `g_k` and to each pair's sum and difference (the maximum of three such
   functions of direction is least where one vanishes or two are equal in size). The triangle is
   cut into bands across `u`; each band is a two-stop `LinearGradientBrush` along its own middle
   line, from the band's least to its greatest reach along the line, coloured by the clause's
   function there and held to `0..=1`.
2. **The bound.** A point of a band differs from the clause's colour by at most half the band's
   width times the rate `r = max_k |g_k · u|`; the brush's ends, being the function at points that
   far from the triangle's own colours, move by at most as much when held. Bands `STOP_TOLERANCE /
   r` wide keep the sum within ADR 4509's quarter level, so with section 15.2's half level the
   read-back stays under one level and ADR 4448's bound needs nothing new.
3. **The count** is the change across the triangle along `u` in quarter levels — at most about a
   thousand for primaries — and does not grow with the triangle's size. A triangle whose bands
   would pass `MOST_MESH_ELEMENTS` is the region, before any is written.
4. **A band is a convex polygon** of up to five corners on the aliased canvas (ADR 4702 point 3),
   bands abutting exactly along shared lines; the reader takes it back as a fan (ADR 4848).

## Consequences

Every colour triangle is markup unless its mesh passes the element bound. A large Gouraud mesh of
many strongly coloured triangles can still pass it; that is the remaining region. The bands are
finer than the job's pixels where the colour changes fast across a small triangle, which costs
elements but no accuracy.
