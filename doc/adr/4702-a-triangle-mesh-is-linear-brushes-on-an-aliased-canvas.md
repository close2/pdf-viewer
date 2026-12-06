# 4702 — A triangle mesh is linear brushes on an aliased canvas

Session 2559. Status: **accepted**. Replaces ADR 4424 point 5 for §8.7.4.5.5 and §8.7.4.5.6;
ECMA-388 sections 10.2, 13.3, 13.5, 18.1.4, 18.1.7, 18.2 and 18.3.2; ADRs 4448 and 4509.

## Context

§8.7.4.5.5 interpolates linearly within a triangle, so what it interpolates is an affine function of
position. With a `/Function` that is one parameter, coloured afterwards: "All linear interpolation
within the triangle mesh shall be done using the t values. After interpolation, the results shall
be passed to the function(s)". Without one, each colour component is its own affine function. ADR
4424 point 5 planned flat triangles subdivided to 1/255; nobody built it, and flat pieces cost
elements as the square of the fineness. The oracle colours a pixel from the triangle containing its
centre, so a mesh has no seams; anti-aliased triangle paths would leave one on every shared edge.

## Decision

1. **A parametric triangle is exact**: one `LinearGradientBrush` along the gradient of `t` measured
   in the list's space (section 18.3.2 step 8 measures after every transform), its start where
   `t = 0` and its end where `t = 1`, `SpreadMethod` `Pad` (the oracle clamps `t` the same way),
   its stops the mesh's ramp re-stopped once within ADR 4509's quarter level. A triangle of one
   `t` is a solid fill. ADR 4509's derivation holds unchanged: under one level.
2. **A colour triangle is exact where its colours lie on one line in colour space within the
   quarter level**: a two-stop brush along it. Otherwise it is cut into four by its edges'
   midpoints, whose colours are the same affine function's, until each piece is; the residual off
   a line halves with each cut. Bounded rather than exact: the bound is the quarter level, and the
   count is decision 4's.
3. **The triangles sit on a canvas with `RenderOptions.EdgeMode="Aliased"`**, inside a
   `VisualBrush` (`TileMode` `None`, viewbox equal to viewport) that fills the shading's own path.
   Section 10.2 asks a consumer to draw it "without performing anti-aliasing", section 18.1.4
   [S11.3] to turn on "each pixel whose center (at x+0.5) is covered by the shape", and section
   18.1.7 [S11.5] that abutting shapes be "rendered without overlap and without gaps": the oracle's
   rule. The path keeps its anti-aliased edge, as the oracle's shape does. One alpha for the whole
   mesh crosses as the path's `Opacity`; a mesh whose alpha varies is a region, as a ramp's is.
4. **A mesh may add at most 100 000 elements**, a tenth of section 18.2's 1 000 000 per page, and
   a triangle is cut at most twelve times; past either the mesh is a `Construct::Shading` region.
   A choice, not a derivation: ten meshes still leave a page of markup.

## Consequences

Strongly three-coloured Gouraud triangles of any size reach the bound and stay regions; triangles
a few pixels across, which is what patches tessellate to (ADR 4703), and every parametric mesh are
markup. A consumer that ignores [S11.5] draws seams; CI's `triangle-mesh` print is the evidence.
