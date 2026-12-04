# 4469 — A clipped group whose alpha is shape is written without its own clip where its elements are inside it

Session 2526. Status: **accepted**. Amends ADR 4450 point 1; ADR 0492; ADR 0280; ISO 32000-2
§8.5.4, §10.7.4, §11.6.4.3.

## Context

ADR 4450 made every isolated group whose `alpha_is_shape` is true and which has a clip a fallback
region, because the oracle composes the clip into such a group as shape, `min(α, C)` (ADR 0492),
and an XPS consumer composes a canvas's clip as a product, `α·C`. On `ausgabe1-evince` that was
29 whole pages and 5 regions, 67 % of the document's pixels with the other fallbacks.

## The clause argument

§8.5.4: "the shape of a transparency group (defined as the union of the shapes of its constituent
objects) shall be influenced both by the clipping path in effect when each of the objects is
painted and by the one in effect at the time the group's results are painted onto its backdrop."
The list states each element's clip as a chain that begins outside the group. Where every element's
chain passes through the group's clip (a nested group counts where each of its elements does,
Table 140's union), the two influences are the same set twice, and §10.7.4's intersection of a set
with itself is the set: the group's shape already lies inside the clip, so the clip at the blit adds
nothing a page can show. This is geometry, not a fit; the oracle's own rule for a chain, the
smallest coverage (ADR 0280), is the same statement on pixels.

## On pixels

An element's coverage under a chain through the clip is at most the clip's (ADR 0280 composes a
chain by the smallest coverage), so where one element reaches a pixel the oracle's `min(α, C)` is
`α`, and the unclipped group a consumer composes is the same pixel. Where two elements both cover
part of an edge pixel, their accumulated alpha passes the clip's coverage: the oracle's `min` takes
it back — the area the two cover inside the clip is the clip's — and an unclipped group does not.
Measured on the test's fixture, a rectangle on the clip's edge with a ring across it: 28 levels.

## Decision

1. `classify::blit_clip` answers `None` for an isolated group whose alpha is shape, all of whose
   elements are painted under a chain through its clip, and no two of whose elements (nor of a
   group among them) have pixel boxes, a pixel wider each side, that meet. The writer opens no
   clip canvas around the group, and each element keeps its own chain inside it.
2. Any other clipped group whose alpha is shape stays ADR 4450's region: with an element outside
   the clip, the group's clip is the only bound on it; with elements meeting, the edge's
   accumulation above.

## Consequences

`ausgabe1-evince` falls from 67 % of its pixels in regions to 2.7 % with this alone, 25.5 MB to
5.6 MB, every page within one level and no inked pixel lost; its regions past sixteen canvases go
too, since the group's chain is no longer written twice. The read-back test plants the old blit
clip and fails by 30 levels; a second test lays the elements over one edge and finds the region.
