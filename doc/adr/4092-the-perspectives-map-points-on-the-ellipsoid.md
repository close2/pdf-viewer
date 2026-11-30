# 4092 — The perspectives and the Orthographic map points on the ellipsoid, and refuse what their view cannot hold

Session 2414. Status: **accepted** and built in
`crates/pdf-model/src/geospatial/projection/perspective.rs`. Context: ADR 4091, ADR 3923 (the Local
Orthographic's outline), Guidance Note 7-2 v74 sections 3.6.4 to 3.6.6, 4.1.1 and 4.1.3.

## Context

Sections 3.6.4.2 and 3.6.4.3 convert geographic 3D coordinates and say "The reverse calculation from
E,N to U,V,W and φ,λ,h is indeterminate": a grid point is a line of sight, and the height picks the
point on it. Their examples are at a height of 73 m. Section 3.6.5's Orthographic is "a special case
of the orthographic vertical perspective in which the ellipsoid height of all mapped points is zero".

## Decision

1. **Height.** A §12.10.4 position is a latitude and a longitude, so every point is at `h = 0` in
   both directions. The forward formulas are kept with their height so that the tests can hold them
   to the printed 73 m examples.
2. **The reverse.** The two orthographic methods use section 3.6.5's Newton iteration. The section
   seeds it "with the center of projection (or some better guess)". From the centre it walks over the
   pole and does not settle for points more than about 90° of longitude round the disc (264 of 20 000
   sampled visible points), so the guess is section 3.6.6's closed form at `αC = 0`, `kC = 1`. That
   closed form's forward is section 3.6.5's term by term, since both expand to the same `V`. The
   iteration then holds the answer to the section's own forward. The Vertical Perspective's reverse
   at `h = 0` is the line from the viewpoint `(0, 0, hV)` through `(E, N, 0)`, carried into geocentric
   coordinates by section 4.1.3's reverse. It meets the ellipsoid first, nearest the viewpoint, at the
   point in sight, which section 4.1.1 turns into a latitude and longitude.
3. **What is refused.** In the forward, a point whose own normal faces away from the viewer (for the
   orthographic methods the far side of the outline, as ADR 3923 has it; for the Vertical Perspective
   beyond its horizon). Without this the formulas fold such a point onto one in front. In the
   reverse, a grid point off the disc or whose line of sight misses the ellipsoid. In
   `Projection::new`, a Vertical Perspective whose viewpoint is on or inside the ellipsoid. The
   section allows a negative `hV` "mathematically", but from inside there is no outline for the
   refusals above to draw.
4. **Parameters.** The topocentric origin (8834 to 8836) plays the natural origin's role, and its
   height is `Parameters::origin_height`, which Colombia Urban uses too. The viewpoint height (8840)
   is the new `Parameters::viewpoint_height`. A WKT string stating no false easting for the two
   perspectives, which define none, is not noted as a reading.

## Consequences

A grid point a perspective would place on two points of the earth is refused, never answered with
the wrong one. A future document whose positions carry heights would need the 3D forms, which
§12.10.4 does not state.
