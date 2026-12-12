# 6717 — A curve's halving depth is bounded by its second differences where `f32` cannot stall it

Session 2814. Status: **accepted**; the per-outline bound it left is ADR 6861. Builds ADR 6518's owed first answer. `CLAUDE.md` principle 2 and its
rule that an optimisation carries its benchmark; ADRs 6317, 6469, 6518; trap 13.
Code: `raster/crates/raster-gpu/src/raster/flatten.rs` (`flattens_within`, `edges_at_most`,
`halving_depth_bound`, `tolerance_squared_at_least`). Callers: `encode/fill.rs`'s `processor_would_flatten`
and `tile_within_time`.

## The decision

1. **Three answers, each a bound on the next, and only the count says no.** `flattens_within` asks the
   depth cap's bound, then `edges_at_most`, then `edges_within`'s count. `edges_at_most` walks the path as
   the count does, but takes each curve's points as `2 << d` from `halving_depth_bound` wherever that bound
   is sound. It counts only the curves where it is not. A bound above `most` falls through to the count, so
   no verdict moves: a tile refused under `Coverage::Compute`, or a reroute declined, is refused or declined
   exactly where it was before.
2. **The bound and its guard**, argued in `halving_depth_bound`'s comment. `d` is the first depth at which
   `M = max(|D1|, |D2|)`, divided by four a level, is at most a quarter of the tolerance (one level of
   slack). At the depth cap, the cap is returned whatever the curve. It is answered only where
   `18·d·s ≤ tolerance` and the tolerance is at least `2^-10`, with `s` the spacing of `f32` at twice the
   largest coordinate. That keeps the halving's rounding under half the tolerance, and a degenerate chord's
   third under an eighth of it.
3. **Squares, and no root.** The first build used `hypot`. It drew the same bytes and was no cheaper
   (ISO p101's priced encode 6.90 ms against 4.53 without the bound, least of 56 frames): the profile put
   glibc's `hypot` and `hypotf` above the walk itself, because a glyph's curves halve one to three levels
   and the count was little more than those roots. The bound now compares squares, against a lower bound
   on the tolerance's square (`tolerance_squared_at_least`, `2^-20` of it taken away), and the exact
   tolerance is computed only for a curve that falls back to the count.

## What it measured

`compute_count` now prints a digest of the priced arm's frames, so two builds can be held to the same
bytes. The build without the bound and the build with it ran page by page, alternating, two passes, four
devices an arm each, on the RX 580 under load average 32 to 48. Encode of the zoom step, least of 56 frames:

| page | priced, before | priced, after | uncounted | frame priced, before / after |
|---|---|---|---|---|
| ISO 32000-2 p101 | 4.11 ms | **2.73** | 0.88 | 7.92 / 6.56 |
| `issue19802.pdf` | 1.43 | 0.92 | 0.38 | 4.65 / 4.00 |
| `bug1815476.pdf` | 1.81 | 0.99 | 0.50 | 4.89 / 3.96 |
| `issue13931.pdf` | 1.06 | 0.77 | 0.21 | 3.34 / 2.62 |
| `xfa_filled_imm1344e.pdf` | 0.89 | 0.50 | 0.25 | 3.53 / 2.83 |
| ISO 32000-2 p1 | 0.49 | 0.35 | 0.18 | 3.04 / 2.88 |
| `opt_demo.pdf` | 1.82 | 1.47 | 1.07–1.35 | 4.55 / 4.31 |

On the text page the count's share of a zoom step's encode falls from 3.2 ms to 1.85 ms. The first sitting
covered sixteen pages under load 60 to 130 with the `hypot` build. Every page's digest was one across
both builds and both arms, there and here. The Type 3 tiling and `generated/shared-resources.pdf` were
left out, as in ADR 6518.

Tests, in `raster/crates/raster-gpu/src/raster/tests/flatten.rs`, failing first against the bound without
its guard: the property sweep over 19 200 curves (shapes open, looped, cusped and collinear; sizes 10⁻³ to
10⁶; offsets 0 to 2·10⁷) found the bound at 32 points where the count wrote 42 near 6·10⁴; the planted
curve at `2^23` (count 128, unguarded bound 32) failed; and `flattens_within` said yes where the count said
no. With the guard, all pass, and the sweep holds the bound to answering nine in ten curves at a page's
coordinates. The arches 9e8 across are bounded at the cap. One correction to ADR 6469's reason: a tiny
curve at large coordinates does not halve to the cap here. A search of every curve within two spacings at
`2^20` to `2^23` found none past 96 points, because its pieces collapse onto one point and the degenerate
chord's test ends them. The bound is unsound there all the same, by a factor of four, as the planted curve
shows.

## What it costs, and what is left

About sixty lines and a derivation a reader must follow to trust them; the tests hold the derivation to the
halving's own output. What is left of the count's cost is the walk: the transform of every control of every
glyph at every view. A bound kept per stored outline in its own space, scaled by the transform's norm at a
view, would skip the walk for a replayed glyph; it is not designed here.
