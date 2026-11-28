# 3924 — Printed values of v74 that its own formulas do not give

Session 2305. Status: **accepted**; the tests in `geospatial/ellipsoid.rs` and
`geospatial/epsg/last_methods_tests.rs` follow it. Context: Guidance Note 7-2 v74, ADRs 1672 and
3921, CLAUDE.md principle 5 (the specification, read; a printed number is checked, not matched).

## Decision

1. **Section 4.1.1's latitude.** v74 prints `φ = 0.939151102 rad` for the North Sea example; the
   section's non-iterative formula and its iteration both give 0.93915110148, which rounds to the
   0.939151101 the 2019 revision printed. v74's correction of `q` (0.937549875) is right, and the
   test holds it; its last digit of `φ` is not, and the test keeps 0.939151101 to half a digit.
2. **Section 3.4.3's Example 2.** Its "first gives" lines repeat Example 1's φF, λF, φ1 and φ2
   (0.48578331 rad is 27°50′, not 32°S), and its φ slot shows λF's −1.0471975512; the remaining
   intermediates — m1, m2, n, C, rF, α, r, θ — are Example 2's, and the formulas reproduce each to its
   digits but α (−0.6306627556 against −0.630662757). The grid point the formulas give from the
   printed point is (1408623.193, 1507641.488), 3 mm and 6 mm from the printed one; the point is
   printed to a thousandth of a second, 3 cm on the ground, so the forward is held to half that and
   the reverse to the printed thousandth of a second. The same bound holds section 3.6.6's
   forward (0.8 mm off at its third decimal) and 3.4.1.1's Example 2.
3. **Section 3.4.1.3's example** is reproduced to every printed digit, intermediates included.

## Consequences

None of these is a formula; no evaluation changes. A later revision that reprints them is read
against this record.
