# 4704 — The reader reads an aliased visual as a mesh

Session 2559. Status: **accepted**. Extends ADR 4428 point 1's read-back to ADRs 4702 and 4703;
ADR 4447.

## Context

Check 3 draws the read-back with `render-cpu`, whose anti-aliasing is a setting of the rasteriser,
not of a command: there is no aliased path in a display list. A consumer honouring section 10.2's
`EdgeMode` draws the triangles as the oracle's `MeshRaster` draws a mesh — each pixel from the
triangle containing its centre.

## Decision

1. **`xps::read` reads a `VisualBrush` whose visual is one canvas with
   `RenderOptions.EdgeMode="Aliased"` as one `ShadingKind::Mesh`** filling the path, its triangles in
   the path's space. Nothing else this writer makes is aliased, and anything else inside such a
   canvas is refused.
2. **Each triangle's corners are what its brush gives them**: a solid colour's three times; a
   two-stop brush whose corners lie on it, the colour at each (exact: the brush is affine across the
   triangle); any other brush, each corner's offset measured in the list's space, under the one
   ramp every such triangle of the mesh must share.

## Consequences

Check 3 compares the oracle's mesh with the read-back's mesh, pixel centre for pixel centre, and the
one-level bound (ADR 4448) applies to meshes as written.
