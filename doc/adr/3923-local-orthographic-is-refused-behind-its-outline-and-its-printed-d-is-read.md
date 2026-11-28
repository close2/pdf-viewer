# 3923 — The Local Orthographic is refused behind its outline, and its printed D is read

Session 2305. Status: **accepted** and built in `geospatial/projection/local_orthographic.rs`.
Context: Guidance Note 7-2 v74 sections 3.6.5 and 3.6.6, ADR 3921.

## Decision

1. **Where the projection reaches.** The section calls the method "an infinite perspective vertical
   projection of the ellipsoid": the east and north components of a point's position from the
   centre, the up component dropped. A point on the far side of the ellipsoid's outline, seen along
   the centre's normal, lands on the same disc as a point in front of it, and neither 3.6.5 nor
   3.6.6 draws the line. The outline is where the point's own ellipsoid normal is perpendicular to
   the centre's — `sin φC sin φ + cos φC cos φ cos(λ − λC) = 0` — and the forward refuses a point
   past it; the reverse refuses a grid point off the disc, where the section's `D` is the root of a
   negative number. Both tested on both sides: 89.9° and 90.1° of normal; a kilometre inside and
   outside the disc's edge.
2. **The printed D.** The example prints `D = 6343357.666`; the formula as printed,
   `D = {(1 – e²) [(a² – Xp²)(1 – e² cos²(φC)) – C²]}^½`, gives 6343357.899, and the printed `Xg` and
   `Zg` (5057874.044, 3872656.155) are what 6343357.899 gives, to the millimetre. 6343357.666 is
   `{(1 – e²)(a² – Xp²)(1 – e² cos²(φC)) – C²}^½`, the bracket closed before `C²`. The formula and
   the two values after it agree and close the round trip; the one printed value is the misprint.
3. **Two more printed slips.** The reverse result is printed `37°37'09'33.877"N` beside 0.656698927
   rad: 37°37'33.877", the forward's input. The forward writes the offsets `EC`, `NC` and the
   reverse `FE`, `FN`: the same two parameters (8816, 8817).
4. **The example's system.** The section names none; its parameters are NAD83(2011) / San Francisco
   SFO-B18 (ftUS)'s (EPSG 10622), rounded: the Dataset states the centre to 1e-10° and the azimuth
   to 1e-10°, the section to a thousandth of a second and a second, 6 cm and 4e-5° apart. The
   example is tested on its printed parameters, and through 10622 to a decimetre.
