# ADR 5421 — `issue14415`'s turn misses separate main from no commit, the one that held it included

Status: accepted, 2026-12-09. Session 2652, a measure round.
Context: ADR 5373 (round 2640's commit cleared; an A/B of main against `47774d3f` owed), ADR 5269
(the turn misses separate no commit; a quiet walk owed), ADR 4749 (a failed gate says why).

## Context

Round 2646's walk on round 2640's tree judged all 36 figures and missed `issue14415.pdf` p1 three
ways: `turn` 64.98 (band to 41.00), `seventh` 58.83 (to 37.90), `step` 23.26 (to 17.60). Its A/B
children at a load of 32 or under read 36.9 to 93.7 on either arm. The train's last walk that held
the row was on `47774d3f`, 135 commits behind main `938ce8d09`. Among those commits `0049b28ab`
(ADR 5270) adds §10.7.4's body question to every stroke `render-raster` encodes, and `f23cd2c7f`
and `48148418c` rework `render-cpu`'s area code, so a cost that buys correctness was a live
possibility, and was the question to settle before any bisect.

## The A/B

Arms from `git worktree add` (submodule directories symlinked to the main checkout): G
`47774d3f4`, M `938ce8d09`. The walk's own `turn_probe` child in release, alternated G M M G,
under `bounded.sh --lock --clock --nice 0`, each child's one-minute load beside it. A first hold
of eight children an arm ran at loads of 96 to 210 and is set aside; the second held thirty an
arm at loads of 20.5 to 192. Times in milliseconds: median, minimum, children inside the band.

| row | band to | G, all 30 | M, all 30 | G, the 6 at load ≤ 32 | M, the 6 at load ≤ 32 |
|---|---|---|---|---|---|
| `turn` | 41.0 | 58.0 / 35.8 / 5 | 60.5 / 37.5 / 5 | 41.3 / 35.8 / 3 | 41.0 / 37.5 / 4 |
| `seventh` | 37.9 | 55.4 / 33.5 / 4 | 59.8 / 35.3 / 2 | 45.1 / 34.3 / 2 | 40.2 / 35.3 / 1 |
| `step` | 17.6 | 21.7 / 13.0 / 8 | 20.5 / 13.9 / 9 | 15.3 / 13.9 / 4 | 15.7 / 13.9 / 5 |

The quiet children's loads were 21.1 to 28.2 (G) and 20.5 to 24.2 (M). The probe's own parts
lean neither way: `turn_encode` quiet medians 17.0 and 15.6, `turn_interp` 12.3 and 13.1.

Instruction counts were tried as a load-free reading and do not serve here: `perf stat -e
instructions:u` of whole children read 19.36 and 19.54 G (G) against 19.04 and 19.69 G (M), and
two `perf record` profiles of each arm reversed which arm spent more in `raster_gpu`'s tiling.
The child's work is not a fixed count: its warm-up spin and the device's pacing run to the clock.

## Decision

**The arms do not separate, so there is no commit to bisect.** Main's quiet children sit on the
band exactly as the commit that held it does: `47774d3f`'s own quiet `turn` median is 41.3
against a band of 41.0, and its `seventh` is inside the band in two of six. The train's walk
that held the row on `47774d3f` read the row at a quieter moment, not on cheaper code. No code
changes, no band moves, and no question is filed: the bands are the owner's, nothing here shows
a cost that a clause bought, and what the row's margin is at a quiet hour is the reading ADR 5269
already owes.

## The quiet-hour walk

The walk (`tools/state.sh turn`) then ran on round 2646's tree, main `9500a5158` with
`0b001532f` and `f4c49ad58`, at a one-minute load of 21.2 at its start and 19.8 at its end, under
the walk's ceiling of 32. It judged 33 of its 36 figures and printed 2 outside:

- `22060_A1_01_Plans.pdf` p1 `turn` 224.57 (band to 216.30), at a device clock of 600 to
  1326 MHz over 168 readings; its `seventh` and `step` were inside.
- `personwithdog.pdf` p1 `step` 132.55 (band to 127.10), at 1366 MHz throughout.

`issue14415` was inside on all three rows, which is what the A/B predicts: the row holds when the
machine is quiet and misses when it is not, on main as on `47774d3f`. `22060`'s `turn` is the one
miss of ADR 5269's three that a quiet hour did not clear, by 8.27 ms with its decode-free `step`
inside; `personwithdog`'s `step` is a miss no earlier record names. Each is a single reading and
neither is attributed here.
