# 6957 — ADR 6518's other pages under the figures, and the narrow curve left on the walk

Session 2844. Status: **accepted** (the measurement); the bound in *The decision* §3 was built, measured and withdrawn by ADR 6981, which corrects the premise of *What the figures leave on the walk*.
Measures what ADR 6861 left: the zoom step's priced encode on the pages ADR 6518 named that round 2832 did
not re-measure. `CLAUDE.md` principle 2 and its rule that an optimisation carries its benchmark; ADRs 6518,
6717, 6766, 6861; trap 13.

## How it was measured

As ADR 6861 measured it: `crates/render-raster/examples/compute_count.rs`, release builds of `main` at
`81233d7a8` (after) and of the same tree with `raster/crates/raster-gpu/src` taken back to `4a9b71d59`, the
commit before the figures (before), each in its own target directory. Page by page, the builds alternating
and their order swapped each pair, two passes, four devices an arm, the RX 580 through RADV, under the walk
lock, load average 23 to 41. Encode of the zoom step, least of 28 frames an arm and pass, in ms:

| page | commands | priced, before | priced, after | uncounted (all four runs) |
|---|---|---|---|---|
| `issue13931.pdf` | 512 | 0.72 / 0.77 | **0.63 / 0.66** | 0.17–0.22 |
| `xfa_filled_imm1344e.pdf` | 574 | 0.47 / 0.48 | 0.25 / 0.27 | 0.20–0.25 |
| ISO 32000-2 p1 | 547 | 0.35 / 0.57 | 0.17 / 0.26 | 0.16–0.26 |
| `opt_demo.pdf` | 463 | 1.12 / 1.30 | 0.72 / 0.67 | 0.58–0.98 |
| `PDF20_AN001-BPC.pdf` | 159 | 4.35 / 5.23 | 3.53 / 5.38 | 2.88–5.64 |
| `issue14415.pdf` | 958 | 8.23 / 19.13 | 9.65 / 8.14 | 7.99–20.74 |
| `22060_A1_01_Plans.pdf` | 54 | 11.30 / 20.33 | 13.03 / 11.41 | 11.38–20.28 |
| `bug1743245.pdf` | 269 | 24.91 / 51.79 | 28.91 / 30.20 | 25.45–51.54 |

Every page's digest was one across both builds, both arms and both passes. Five pages show no count on
either build: their priced and uncounted arms sit inside one another's spread, so ADR 6717's per-curve
bound had already taken what ADR 6518 measured there (`bug1743245`'s 33 ms among it). Three were closed by
the figures. **`issue13931` alone still pays**: about 0.45 ms an arm, the figures taking 0.1 of it.

## What the figures leave on the walk

A build with one line written per ask of `flattens_within` (not kept) drew `issue13931` once: of 6 592
asks, 3 854 were answered by the figures and 2 738 by the per-curve walk; the count was never reached. All
2 738 are one Calibri glyph of 32 curves and 8 lines whose figures decline (`depth_at` is `None`) at every
view: its narrowest curve spans 0.0055 em where its others span tenths of one. At the step's stretch of
about 21 that span is 0.12 px, a relative tolerance of 0.0036 px. The glyph's bend asks three levels, and at
twice the page's coordinates (under 4 096 px, an `f32` spacing of `2^-12`) ADR 6717's guard reads
`18 · 3 · 2^-12 = 0.013`, past the tolerance. So the guard declines the whole outline for one curve, and
every frame transforms all forty segments' controls again.

## The decision

1. **ADR 6518's question is answered on every page it named.** On none of them is the count where a zoom
   step's time goes; on `issue13931` the per-curve walk is.
2. **The guard is right to decline that curve.** The narrow curve's own `halving_depth_bound` meets the same
   guard, and nothing here shows its halving cannot stall; the figures may not answer for it at its depth.
3. **A sound bound reaches it, by charging the curves the figures cannot answer for at the depth cap.** The
   cap's bound, `2 << MOST_DEPTH` points a curve, holds whatever `f32` does. Kept per span octave below the
   outline's widest curve (eight octaves, the last open), the figures give each octave its curves and its
   own reach, least span and bend; at a view each octave asks `depth_at`'s question with its own figures and
   the outline's extent, and an octave that declines is charged at the cap. Here that is
   `31 · 16 + 131 072 + 8 ≈ 131 600` edges against a `most` of 539 000: the glyph answers in constant time.
   It is never below the per-curve bound, because an octave that answers bounds each of its curves as
   ADR 6861's figures do, and one that does not is charged the cap's exact bound.
4. **Built next, failing first**: this glyph's shape (one curve 1/50 of the others' span) at the page's
   coordinates, answered by the figures; the sweep of ADR 6861 held never below the count with the octaves;
   the planted far glyph still reaching the count. Not here: the round's wall went to a walk-lock queue.

## What it costs, and what is left

Until it is built, `issue13931`'s step pays the walk, about 0.45 ms of a 2.5 ms frame. The octaves cost
24 numbers an outline more than ADR 6861's seven, and eight depth questions a view where one is asked now.
