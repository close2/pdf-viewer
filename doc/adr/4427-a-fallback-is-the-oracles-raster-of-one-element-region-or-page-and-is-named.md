# 4427 — A fallback is the oracle's raster of one element, region or page, and the report names it

Session 2519. Status: **accepted**. RFC 0017 §3.5 and §3.8; ADR 4337 point 5's levels.

## Context

The owner: "be extra careful that what we print is correct", and A1762: rasterising "only ... a
fallback, or if the user explicitly asked for rasterizing". A fallback that nobody hears about is
the silent difference this program exists to avoid.

## Decision

1. **Three sizes, smallest first.** An *element* (a sampled shading, a mesh past its bound, a ramp
   past 100 stops) is its own pixels in its bounding box. A *region* (ADR 4425 point 4, a clip chain
   deeper than 16) is the oracle's raster of every command up to and including it over its bounding
   box, placed opaque, with later commands written over it as vectors. A *page* is the whole page
   as one raster: a transfer function the writer cannot pre-apply, regions covering more than half
   the page, or a region inside a construct that cannot be split.
2. **Every fallback is a report line**: page, rectangle in points, the construct by its RFC 0017
   §3.5 row name, the resolution, and the bytes it cost. `--report json` carries them as a list.
3. **A fallback is not a loss.** The oracle drew it, so nothing of the page is missing, and it does
   not pass through ADR 4337's four levels. A reader who wants none asks `--no-fallback`, and the
   job then refuses with status 5, naming each.
4. **`--raster`** is the reader's request for every page as a fallback page, the route of RFC 0017's
   first proposal.

## Consequences

A job's report says how much of it is vector, which check 4's corpus walk counts as evidence (not
as a band). The phase 2 census of fallback area per corpus file decides which fallback rows are
worth a construction next.
