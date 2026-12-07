# 4848 — The reader reads a convex polygon of an aliased canvas as a fan

Session 2580. Status: **accepted**. Extends ADR 4704 for ADR 4846's bands.

## Context

ADR 4704 reads an aliased canvas of triangles as one `ShadingKind::Mesh`. A band of a triangle is
a convex polygon of three to five corners, filled by a two-stop brush whose ends lie on its least
and greatest corners along the brush.

## Decision

1. **A closed path of three or more straight segments is a convex polygon**, read as the fan of
   triangles from its first corner, each corner carrying what its brush gives it, exactly as a
   triangle's do. A polygon's brush being affine across it, the fan's interpolation is the brush.
2. **A corner within a ten-thousandth of the brush's ends is on it**, where it was a millionth: a
   band's corners are the brush's ends by construction, and single precision over a band thousands
   of units long misses a millionth. The colour a ten-thousandth moves is under a two-hundredth of
   a level, and the offset is held to `0..=1` before the ramp is read.

## Consequences

The read-back of a band is the band; check 3 compares mesh with mesh as before.
