# 4703 — A patch mesh is tessellated at the job's pixels, as the oracle tessellates it

Session 2559. Status: **accepted**. Replaces ADR 4424 point 5 for §8.7.4.5.7 and §8.7.4.5.8, under
ADR 4702; ADR 1217.

## Context

A type 6 or 7 patch is a mapping of the unit square, "a control surface rather than a painting
geometry" (§8.7.4.5.7 NOTE), and the oracle tessellates it where the device's pixels are known
(`PatchMesh::tessellate`, ADR 1217): the fineness is a question in device pixels and §10.7.3's
smoothness. The writer knows the job's pixels, the same transform the oracle draws the page through.

## Decision

1. **The writer asks `PatchMesh::tessellate` the oracle's question** — the mesh's coordinates onto
   the job's pixels — and writes the triangles it returns by ADR 4702. Each patch corner kind
   becomes the triangle kind the oracle draws: parameters stay parameters, colours and a lattice's
   converted colours become colour triangles.
2. **Bounded, not exact**: the triangles are the oracle's at the job's resolution. A printer at a
   finer one draws the same facets larger, as it draws a region's pixels larger; the facet is the
   oracle's own §10.7.2 flatness at the job's pixels.

## Consequences

A parametric patch is markup whatever its colours; a colour patch is markup where its tessellated
triangles lie on a line within the quarter level after ADR 4702's cuts, which small triangles
usually do, and otherwise a region. CI's `patch-mesh` print is the evidence of the consumer.
