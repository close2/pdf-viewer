# 4897 — Transfer functions stay the page, and one affine map is the statement

Session 2586. Status: **accepted** (the reading); the construction is **proposed**. Narrows ADR
4426's "colours rewritten where every mark is opaque"; review 2584's stale row "transfer
functions". ADRs 0570, 1125, 3769; ISO 32000-2 §10.5, §11.7.5.2, §11.7.5.3.

## Context

§11.7.5.3's NOTE places the transfer function where "all colour compositing has been completed and
rasterization is being performed", and §11.7.5.2 chooses it per point by "the topmost elementary
object in the entire page stack that has a nonzero object shape value". The oracle maps the finished
pixel through that function (`pdf_render::transfer_channel`, ADR 1125). XPS has no transfer; a
writer can only rewrite each mark's colours, before a consumer composites and anti-aliases.

## Decision

1. **Rewriting is not exact in general, opacity notwithstanding.** At an anti-aliased edge the
   oracle prints `T(a·c1 + (1 − a)·c2)` and a rewritten package `a·T(c1) + (1 − a)·T(c2)`; for a
   step table the two differ by its whole range. ADR 4426's condition — every mark opaque — does not
   remove edges, so it does not make the rewrite exact. Where two marks carry different functions,
   their shared edge differs as well. The page stays one raster (`TransferFunction`).
2. **The exact statement**: one map per channel that is affine, `T(x) = α·x + β` (the identity and
   the negative `1 − x` among them), in force for every mark and the page's default alike.
   An affine map commutes with every convex combination, so with anti-aliasing, source-over at any
   alpha, a gradient's interpolation between stops and an image's resampling: rewriting each solid
   colour, each stop and each sample is the oracle's page within the tables' rounding. It also
   needs sRGB colour (a `ContextColor` cannot be rewritten). It is proposed for a later round,
   after a census of the transfers the corpus states.

## Consequences

None in the package this round. RFC 0017 §3.5's row names the statement.
