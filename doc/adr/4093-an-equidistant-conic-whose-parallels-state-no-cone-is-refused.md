# 4093 — An Equidistant Conic whose standard parallels state no cone is refused

Session 2414. Status: **accepted** and built in
`crates/pdf-model/src/geospatial/projection/equidistant_conic.rs`. Context: ADR 4091, Guidance Note
7-2 v74 section 3.4.5.

Section 3.4.5's `n = a (m1 – m2) / (M2 – M1)` is nought over nought where the two standard parallels
are one parallel, and nought where they lie either side of the equator at one distance. In that case
`G = m1/n + M1/a` is infinite and the surface is a cylinder. The section prints no formula for either
case. Its tangent-cone limit, `n = sin φ1`, can be derived, but the section does not state it, so
`Projection::new` refuses both cases with `Refusal::Unsupported`. A thousandth of a degree beside
either case answers. A negative `n` is the section's own southern case, with both `atan2` arguments
reversed, and is built.

**Reopened when** a document or a carried system states one parallel twice.
