# 2652 — `issue14415`'s turn misses separate main from no commit, and a quiet walk holds it

2026-12-09, `pdf-viewer-lane6`, on round 2646's `f4c49ad58` (main `9500a5158` and two unmerged
commits; main is `938ce8d09`).

- **The A/B (ADR 5421).** Main `938ce8d09` (M) against `47774d3f4` (G), the train's last walk
  that held the row, 135 commits apart. Arms from `git worktree add` with the submodule
  directories symlinked, the walk's own `turn_probe` child in release on `issue14415` p1,
  alternated G M M G under `bounded.sh --lock --clock --nice 0`, each child's load beside it.
  A first hold (8 an arm, loads 96 to 210) is set aside; the second held 30 an arm at 20.5 to
  192. Medians / minima ms: `turn` 58.0 / 35.8 against 60.5 / 37.5, `seventh` 55.4 / 33.5
  against 59.8 / 35.3, `step` 21.7 / 13.0 against 20.5 / 13.9. The six children of each arm at
  a load of 32 or under: `turn` 41.3 against 41.0 (band 41.0), `seventh` 45.1 against 40.2
  (37.9), `step` 15.3 against 15.7 (17.6). **They do not separate**, so nothing was bisected:
  `47774d3f`'s own quiet children sit on the band as main's do.
- **Instruction counts do not stand in for the clock here.** `perf stat` of whole children read
  19.04 to 19.69 G on either arm, and two `perf record` profiles of each reversed which arm spent
  more in `raster_gpu`'s tiling: the child's warm-up and the device's pacing run to the clock.
- **Item 2, the quiet-hour walk (ADR 5269).** `tools/state.sh turn` on this tree at a load of
  21.2 to 19.8: 33 judged, 2 outside. `22060` `turn` 224.57 (band to 216.30; `seventh` and
  `step` inside); `personwithdog` `step` 132.55 (to 127.10). `issue14415` inside on all three.
- **No code changed**, no band moved, no question filed: no cost here is a clause's.
- **Ledger.** No row touched.

**Left, in order.** (1) `22060`'s `turn` misses by 8.27 ms at a quiet hour with its decode-free
`step` inside: an A/B of main against `f03306067` (ADR 5269's last holder) on `turn` alone, at a
load of 32 or under. (2) `personwithdog`'s `step` 132.55 at 1366 MHz throughout: one reading, no
earlier record names it; read it again on the next quiet walk before any A/B. (3) The turn
section's filter prints only misses, so a quiet walk's in-band readings of a watched row are not
in the log; keeping the watched rows' lines would let a record cite them.

**Gates.** No crate touched, so no tier 1, nextest or rustdoc is owed and
`expected-failures-current.json` is unchanged. Turn walk 101 (33 judged, 2 outside, above).
Conformance after `git add -N` 0 (511 passed, 0 failed).
