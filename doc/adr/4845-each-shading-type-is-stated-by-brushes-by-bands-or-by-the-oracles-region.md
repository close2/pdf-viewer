# 4845 — Each shading type is stated by brushes, by bands, or by the oracle's region

Session 2580. Status: **accepted**. Reads ISO 32000-2 §8.7.4.5.1 to §8.7.4.5.8 and §10.7.3 against
ECMA-388 section 13's brushes and section 18.3's gradients for the XPS writer (RFC 0017 §3.5);
ADRs 4509, 4701 to 4704, 4846 and 4847.

## Context

The writer owes a print "as §8.7.4.5 paints" each shading, and check 3 holds the read-back to the
oracle within one level (ADR 4448). Section 13 offers `SolidColorBrush`, `ImageBrush`,
`VisualBrush`, `LinearGradientBrush` and `RadialGradientBrush`; section 18.3 colours a point of a
gradient from one scalar (its projection on the start–end line, step 8, or its ellipse, section
18.3.3), interpolated between stops of eight bits a channel (section 15.2), and section 17's only
composition is source-over. §10.7.3: "Smoothness is the allowable colour error between a shading
approximated by piecewise linear interpolation and the true value of a (possibly non-linear)
shading function"; the writer's tolerance is ADR 4509's quarter level, finer than the oracle's own
1/256 and than any `/SM` a file states coarser than 1/1020.

## Decision

| type | route | bound against the oracle | cost |
|---|---|---|---|
| 1, function-based (§8.7.4.5.2) | the oracle's region (ADR 4847) | exact at the job's pixels | a PNG of the element |
| 2, axial (§8.7.4.5.3) | one `LinearGradientBrush` (ADR 4509) | quarter level + half a level of stop | stops, at most 100 |
| 3, radial (§8.7.4.5.4) | one `RadialGradientBrush`; a cone or equal radii is the region (ADR 4509) | as type 2 | as type 2 |
| 4, 5 with `/Function` | one linear brush a triangle along the gradient of `t` (ADR 4702 point 1) | as type 2 | one brush a triangle |
| 4, 5, colours on a line | a two-stop brush (ADR 4702 point 2) | quarter + half | one brush a triangle |
| 4, 5, colours off a line | bands across the least-varying direction (ADR 4846) | quarter + half, whatever the size | bands = the cross change in quarter levels, at most about a thousand a triangle |
| 6, 7 | tessellated at the job's pixels as the oracle tessellates (ADR 4703), then the rows above | as the rows above, at the oracle's facets | the oracle's triangle count |

No markup row is exact: each is held to ADR 4509's quarter level, by re-stopping a ramp (types 2
and 3 and the parametric triangle) or by subdividing (the colour triangle's bands), and each count
follows from that tolerance rather than from a tuned depth. The device resolution enters where the oracle's own picture depends on it: the patch
tessellation (ADR 4703) and the type 1 grid (ADR 4847). A mesh still adds at most
`MOST_MESH_ELEMENTS` (ADR 4702 point 4); past it, and for an alpha that varies, it is the region.

## Consequences

A Gouraud triangle of any size and any colours is markup within one level; a page of such
triangles reaches the element bound sooner than parametric ones. Type 1 is the one type left a
region, and ADR 4847 names what would change that.
