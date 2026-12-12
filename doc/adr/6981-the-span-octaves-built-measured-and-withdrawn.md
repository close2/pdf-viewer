# 6981 — The span octaves, built, measured and withdrawn: `issue13931`'s glyph is small throughout

Session 2847. Status: **accepted** (the withdrawal); ADR 6957 §3 stays unbuilt, and its premise is
corrected here. `CLAUDE.md` principle 2 and its rule that an optimisation carries its benchmark;
ADRs 6518, 6717, 6861, 6957; trap 13.

## What was built

ADR 6957 §3 as designed, in `raster/crates/raster-gpu/src/raster/flatten.rs`: ADR 6861's three figures
kept per octave of span below the outline's widest curve (eight, the last open), the view's figures read
once, each octave asking ADR 6861's depth and ADR 6717's guard with its own figures, an octave that
declines charged the cap's `2 << 16` points a curve. It is sound: each octave's figures bound its own
curves, so ADR 6861's derivation holds per octave, and the depth is monotone in the figures, so the bound
is never above ADR 6861's. Tests held it: a glyph of the shape ADR 6957 described (31 curves 0.3 em
across, one 0.0055 em, 8 lines, a stretch of 21 at coordinates past `2^10`) failed first at 4 194 312
edges and passed at one cap and short of two; the sweep held every curve's own depth at or below its
octave's; with the guard taken out of the octave's depth, four tests failed (the sweep, the verdict test,
the planted far glyph, the new glyph). The patch is not kept in the tree.

## What it measured

`compute_count`, `main` at `8da7a5ad4` (before) against the octaves (after), release builds, alternating,
two passes, four devices an arm, the RX 580, under the walk lock, load 33 to 74. Priced encode of the zoom
step, least of 28 frames, in ms, with the uncounted arm beside it:

| page | before | after | uncounted |
|---|---|---|---|
| `issue13931.pdf` | 0.660 / 0.674 | 0.744 / 0.686 | 0.20–0.23 |
| ISO 32000-2 p101 | 1.608 / 1.027 | 0.985 / 0.905 | 0.86–1.33 |
| `issue19802.pdf` | 0.358 / 0.410 | 0.373 / 0.443 | 0.35–0.38 |
| `bug1815476.pdf` | 0.565 / 0.502 | 0.820 / 0.479 | 0.47–0.83 |

Every page's digest was one across builds, arms and passes (`ea48de260a45caca`, `11af876546b8dcaa`,
`abac0b0f4b49f22e`, `196368992b3976aa`). `issue13931` pays the count as before; the other three had no
count left to take (ADR 6861).

## Why: the premise was wrong

A build writing each outline's octaves wherever its bound passed 100 000 edges (not kept) drew
`issue13931` once. The glyph ADR 6957 found is not one narrow curve among wide ones. Its **widest** curve
spans 0.0196 em, 0.41 px at the step's stretch of about 21; its 32 curves fall in the first two octaves,
17 of 0.0100 to 0.0196 em and 15 of 0.0055 to 0.0098 em. At a stretch of 10.45 to 21.1 both octaves
decline; from 21.3 the wider answers at depth 3 and the narrower declines, so the outline is charged
`15 · 131 072` points, past the `most` of 539 000. Each of the fifteen declines on its own: its relative
tolerance is 0.0036 to 0.0064 px against the guard's `18 · 3 · 2^-12 = 0.013`. ADR 6957 read the least
span from the figures and took the others to span "tenths of one"; they span hundredths.

## The decision

1. **The octaves are withdrawn.** They move no measured page, and an optimisation without a benchmark is
   what principle 2's rule forbids. ADR 6957 §2 stands: the guard is right to decline these curves.
2. **What would reach this glyph is a bound for a curve the guard declines**, not a finer grouping of the
   curves it accepts. None is derived: the per-level rounding term `8.5 · d · s` reaches these curves'
   tolerances, 15 to 26 spacings, by the second to the fourth level, so ADR 6717's argument cannot give
   one. A proof would have to rest on
   the computed pieces never leaving their parent's hull, and the stall that hull allows has no bound
   short of the cap.

## What it costs, and what is left

Nothing in the tree. `issue13931`'s step keeps paying the walk, about 0.45 ms of a 2.5 ms frame, on the
one page measured where it shows.
