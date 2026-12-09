# ADR 5269 — The turn gate's misses in round 2625 separate no commit from the last walk that held them

Status: accepted, 2026-12-09. Session 2633, a measure round.
Context: ADRs 4676, 4909 and 4910 (`DCTDecode` crosses to a pool of confined workers), 5110 (the
region's copy runs on scoped threads), record 2625.

## Context

Round 2625's turn walk exited 101 with 3 of 36 figures outside their bands:
`issue12841_reduced.pdf` p1 `turn` 209 ms and `seventh` 209.8 (band to 152.4), and
`22060_A1_01_Plans.pdf` p1 `turn` 218 (band to 216.3). 2625 changed `viewer-core`, which
`render-raster` does not depend on. A miss is a regression until an A/B clears it.

## The last walk that held both rows

The post-merge train's turn walk judged all 36 figures inside on `47774d3f` (2026-12-04), and has
not run since. Inside `render-raster`'s closure (`cargo tree -e normal,build,dev`) the commits after
it that reach these two rows are `f03306067` (round 2588: `DCTDecode` through the worker pool) and
`faad7558a` (ADR 5110: the region's copy out on scoped threads rather than rayon's pool). Round
2588's own walks ran on `f03306067` and held every photograph row, at a one-minute load of about
20: `22060` `turn` 176.2, `issue12841` 108.8. So `f03306067` is the last commit whose walk held
both rows, and ADR 4910 had already priced the pool on them: medians 193.6 against 152.0 in place
and 128.3 against 103.6, leaving 22.7 and 24.1 ms under the two ceilings.

## The A/B

The turn walk's own child, its environment, five rounds and the quickest round's figure; release
builds of `git archive` exports of `f03306067` (F) and of main with 2625 (M, `5082f31aa`), each
with its own sandbox worker; F M M F per repetition, under `tools/bounded.sh --lock --clock` at
`nice` 0 (ADR 4910's reason). Other lanes' builds and tests and another user's valgrind runs ran
throughout. Milliseconds, `turn`:

| hold | row | load | F median (min) | M median (min) |
|---|---|---|---|---|
| 1, six an arm | `issue12841` | 104–302 | 278.1 (154.4) | 219.6 (154.6) |
| 1, six an arm | `22060` | 58–90 | 506.6 (396.9) | 561.8 (483.2) |
| 2, ten an arm | `22060` | 28–316 | 380.1 (224.6) | 499.5 (202.5) |

In hold 2 the children at a load of 36 or under read F 238.4, 277.4, 224.6 and M 202.5, 211.5,
239.2. The first hold's lean towards F on `22060` reverses in the second, and in each hold the
spread inside an arm is several times the difference between them. **Nothing separates the two
arms**, so no commit after the last held walk is a regression these readings can see, and there
is nothing to bisect. Round 2625's own A/B against `02b2648a9` agreed.

## The walk afterwards

`tools/state.sh turn` on this round's tree (main, 2625 and ADR 5270, which reaches no photograph
row), from 01:20 on 2026-12-09, judged 18 of 36 figures under its load ceiling of 32 and found 8
outside. The three it printed are `22060`: `turn` 243.2 (band to 216.3), `seventh` 248.5 (to
216.2) and **`step` 62.3 (to 50.9)**, the device's clock spread from 600 to 1366 MHz over the
`turn` readings. A `step` redraws a page already resident and decodes nothing, so it is not the
crossing: the whole page was slower in that walk. The other five were not printed.

## Decision

No commit after the last held walk separates from it, so there is nothing to bisect and no change
to undo; ADR 4910's pool left about 23 ms under each ceiling, and the misses read like the
machine's load and the device's clock on that margin. **That is not yet shown**: main's quietest
A/B children read 202.5 and 211.5 on `22060`, inside, but the walk under its own ceiling missed
`22060` three ways, one of them with no decode in it. No band is widened, and none is questioned:
the bands are the owner's, and nothing here says they are wrong. What is owed is a walk at a quiet
hour, with every outside line kept, and an A/B of `22060`'s `step` beside its `turn`.
