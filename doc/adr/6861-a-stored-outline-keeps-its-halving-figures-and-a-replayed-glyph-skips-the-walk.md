# 6861 — A stored outline keeps its halving figures, and a replayed glyph skips the walk

Session 2832. Status: **accepted**. Builds what ADR 6717 left undesigned. `CLAUDE.md` principle 2 and its
rule that an optimisation carries its benchmark; ADRs 6317, 6469, 6518, 6717; trap 13.
Code: `raster/crates/raster-gpu/src/raster/flatten.rs` (`OutlineHalving`, `flattens_within`),
`resources.rs` (`StoredOutline::flattens_within`). Callers: `encode/fill.rs`'s `processor_would_flatten`
and `tile_within_time`, `encode/replay.rs` through `refuse_past_time`.

## The decision

1. **Four figures per stored outline, read once.** `OutlineHalving::of` walks the outline's curves in its
   own space as the edge walk does: the longest second difference over all curves, the least span (the
   largest distance between one curve's controls), the largest ratio of the two within one curve, the
   largest `|x|` and `|y|`, and the counts of curves and of lines and closes. A curve whose four controls
   are one point is left out of the figures; it is one flat piece of two points at any view. The figures
   sit in a `OnceLock` on `StoredOutline`, filled by the first frame that prices the outline, so an
   outline nobody prices costs nothing (principle 2's *nothing eager*).
2. **At a view, one depth for every curve, in constant time.** `depth_at` takes the linear part's
   singular values, rounded outward by `2^-16`, and bounds what `halving_depth_bound` would read for
   each curve: a second difference lengthens by at most the largest singular value, a span shortens by
   at most the smallest, and each device coordinate errs by at most `2^-22` of the largest
   `|a·x| + |c·y| + |e|` the extent allows. Both of the curve tolerance's terms are asked: the quarter
   pixel against the longest second difference, and `2^-5` of the diagonal against the ratio (at most
   2 whatever the curve). The guard of ADR 6717, `18·d·s` within the tolerance and the tolerance at
   least `2^-10`, is asked at the largest coordinate the stored extent and the view's transform allow,
   and at the least tolerance any curve can have; past it the answer is `None`. The argument is in
   `depth_at`'s comment.
3. **A fourth answer, first.** `flattens_within` asks the outline's bound (the curves times `2 << d`, plus
   the lines and closes, or the depth cap's where `depth_at` declines), then ADR 6717's per-curve walk,
   then the count. As before, only the count says no, so no verdict moves.
4. **The singular values, not the Frobenius norm.** The first build bounded the largest stretch by the
   Frobenius norm. On a view that keeps angles the norm is `√2` past the stretch and the bound on the
   least stretch `√2` short, which declined the planted glyph for the wrong reason (its span went
   negative before the guard was asked, which hid the guard from that test). The closed form costs two roots per view, not per curve.

## What it measured

`crates/render-raster/examples/compute_count.rs`, the build without the figures and the build with them,
page by page, alternating, two passes, four devices an arm, the RX 580, load average 25 to 28. Encode of
the zoom step, least of 28 frames an arm and pass:

| page | priced, before | priced, after | uncounted |
|---|---|---|---|
| ISO 32000-2 p101 | 2.72 / 2.98 ms | **0.92 / 0.99** | 0.77–1.01 |
| `issue19802.pdf` | 0.90 / 0.95 | 0.35 / 0.44 | 0.36–0.43 |
| `bug1815476.pdf` | 0.88 / 1.16 | 0.58 / 0.70 | 0.45–0.60 |

The priced arm now costs what the uncounted arm costs, within the sitting's spread, on the text page.
Every page's digest (`11af876546b8dcaa`, `abac0b0f4b49f22e`, `196368992b3976aa`) was one across both
builds, both arms and both passes, and is round 2814's.

Tests, in `raster/crates/raster-gpu/src/raster/tests/flatten.rs`: a property sweep of 60 outlines of six
curves each (open, looped, cusped, collinear, one-point; 10⁻³ to 10³ units across) under 144 views
(scales 10⁻³ to 300, turned, sheared, moved 0 to 8.4·10⁶), holding the outline's bound never below the
count and every curve's own depth at or below the outline's wherever it answers, and the figures to
answering nine in ten outlines a page draws; the planted curve stored about the origin and moved to
`2^23` by the view, which declines and reaches the count. With the guard taken out, three tests fail:
the sweep (a curve 10⁻³ across at scale 300, its own bound declining where the outline's answered), the
verdict test (yes at 127 edges against a count of 128), and the planted glyph.

## What it costs, and what is left

About 220 lines and a second derivation that leans on ADR 6717's. The figures are seven numbers an
outline. What is left of a zoom step's priced encode on the text page is the uncounted lane's own, so the
count is no longer where a zoom step's time goes; ADR 6518's other pages were not re-measured here.
