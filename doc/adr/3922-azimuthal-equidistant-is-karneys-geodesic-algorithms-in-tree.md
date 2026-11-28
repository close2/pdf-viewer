# 3922 — Azimuthal Equidistant is Karney's geodesic algorithms, in the tree

Session 2305. Status: **accepted** and built in `geospatial/projection/geodesic.rs` and
`azimuthal_equidistant.rs`. Context: Guidance Note 7-2 v74 section 3.6.3.3, ADR 3921; Karney,
"Algorithms for geodesics", J. Geod. 87(1), 2013 (arXiv:1109.4448).

## Decision

Section 3.6.3.3 prints no formulas of its own: `E = FE + s12 sin α12`, `N = FN + s12 cos α12`, with
`s12` and `α12` "computed using Karney's formula for the inverse geodetic problem", and back through
"the direct geodetic problem". It names the paper and PROJ's `aeqd.cpp`. The paper is the
definition read; PROJ is an implementation, evidence at most. The two problems are written in the
tree from the paper's equations, each step citing its number: the series to ε⁶ (17, 18, 21, 24, 25,
42, 43), the direct problem by Helmert's reversion (20), the inverse by Newton's method on α1 with
(46) and (47), started from (48)–(51) or, nearly antipodal, the astroid (53)–(57) with (55)'s root
by Vermeille's closed form, which the paper names. No crate is added: the work is a few hundred
lines of arithmetic the paper states completely, the kind this tree writes from its source.

Four readings, each a choice where the paper is silent or the program's input differs from it:

1. **Near-antipodal is a number here.** The paper says the spherical start is "inadequate for nearly
   antipodal points" and states no bound. The astroid starts the search where `cos σ12 < 0` and
   `sin σ12 < 6|n|π cos² β1`, six times the astroid's extent; Newton's method from either start is
   guarded by bisection of the bracket its own steps establish, so the choice moves the iteration
   count, never the answer. The paper's Tables 4 to 6 are the test of that path.
2. **A pole has azimuths.** `cos β` is held at no less than 1.49e-154, so a pole is the limit of a
   point approaching along its own meridian; WGS 84 / Equi7 Antarctica's origin is the south pole,
   and its azimuths are measured from the origin's meridian as that limit has them.
3. **The reverse is refused past the cut.** A geodesic from the origin is shortest until it meets the
   circle of opposite latitude, at σ12 = π (the paper's section 5); the forward map's image stops
   there, so a grid point further out along its azimuth has no point, and is refused rather than
   answered with a point whose own forward is elsewhere. Tested on both sides, a kilometre each way
   from the origin's antipode.
4. **Table 3 to 1e-7°.** The paper takes latitudes in degrees and reduces them exactly; a latitude
   in radians carries 1.1e-16 rad of rounding, and Table 3's two points are 1.7e-7 rad apart, so
   its eleventh decimal of azimuth is past what such an input determines. Its distance is held to
   the printed micrometre, Tables 2, 4 and 6 to their printed digits.

## Consequences

The geodesic module is `pub(super)` to the projections; a later method or measurement that needs
geodesic distance (§12.9's measure dictionaries on a geospatial page) has it.
