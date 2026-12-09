# ADR 5373 — Round 2640's commit reaches no code the turn walk runs, and the walk prints every miss

Status: accepted, 2026-12-09. Session 2646, a measure round.
Context: ADR 5269 (the turn misses separate no commit, and every outside line is to be kept),
ADR 5325 (round 2640's commit, `0595996ad`), ADR 4749 (a failed gate says why).

## Context

Round 2640's turn walk exited 101 with "4 outside". It printed three of them: `issue14415.pdf` p1
`turn` 41.44 (band to 41.00) and `seventh` 40.17 (to 37.90), and
`ContentStreamNoCycleType3insideType3.pdf` p1 `seventh` 3184.92 (to 3039.50). `0595996ad` was
held from merging until an A/B cleared it.

## Why the fourth was not printed

`tools/state.sh`'s turn section filtered the gate's output down to `^turn path:|figures banded`.
The figures outside their bands reached the log only through `run`'s `failure_reasons`, which
keeps a panic's `panicked at` line and **three** message lines under it (ADR 4749). The gate's
panic lists one line per miss, so any miss after the third was counted and never printed. The
section's filter now also keeps the gate's own `: OUTSIDE` line for each figure, so every miss
is printed whatever the panic's length. ADR 4749's three-line cap is unchanged: it suits a panic
whose first lines say why.

## What `0595996ad` changes, against what the walk's child runs

`git diff 4d005ea8f 0595996ad` touches `render-cpu/src/stroke.rs`, `print-job`'s XPS figures,
tests, documents, and a doc comment in `pdf-render/src/mitre.rs`. The turn walk's child is
`render-raster/tests/turn_path.rs`. It draws on the device and names no `render_cpu` item:
`render-cpu` is a dev-dependency of `render-raster`, there for the comparison tests. `print-job`
is not linked at all. So the two arms execute the same code. Within `render-cpu` itself, the
change returns *earlier* for a stroke whose limit is at or under 90.51, which includes Table 52's
default of 10 that the Type 3 page uses (it states no `M`, `j` or `d`). Before the change, that
stroke walked `mitre_wedges` first.

## The A/B

Arms were built from `git worktree add` (submodule directories symlinked to the main checkout,
as the lanes are): F `0595996ad`, M `4d005ea8f`. The walk's own `turn_probe` child ran in
release, F M M F five times on each page, under one `bounded.sh --lock --clock --nice 0`, with
each child's one-minute load beside it. Times in milliseconds: median, then minimum, then children
inside the band out of 10.

| row | band to | F | M |
|---|---|---|---|
| `issue14415` `turn` | 41.0 | 45.1 / 38.7 / 3 | 50.6 / 35.1 / 2 |
| `issue14415` `seventh` | 37.9 | 46.9 / 38.1 / 0 | 43.9 / 36.6 / 2 |
| `issue14415` `step` | 17.6 | 18.4 / 14.1 / 4 | 16.4 / 13.2 / 6 |
| `Type3insideType3` `turn` | 2967.6 | 2889.7 / 2282.2 / 8 | 2526.0 / 2388.6 / 9 |
| `Type3insideType3` `seventh` | 3039.5 | 2661.3 / 2366.5 / 7 | 2537.8 / 2388.6 / 9 |
| `Type3insideType3` `step` | 1083.9 | 1019.0 / 870.6 / 6 | 1003.1 / 883.9 / 7 |

The loads ran from 4.7 to 179 (other lanes' builds and walks). On `issue14415` the lean changes
sign between `turn` and `seventh`. On the Type 3 page F's medians are higher and its minima lower.
Within each arm the spread is several times the gap between the arms.

## Decision

**Nothing separates the two arms, and the commit cannot separate them**: the code the walk's
child executes is the same in both. So `0595996ad` is cleared, and no band moves. The misses are
the same machine load ADR 5269 read: `issue14415`'s `seventh` is inside its band in no F child and
2 M children, both arms well above the six readings the band was set from (28.95 to 31.56).

## The walk afterwards

This round's tree (`0595996ad` rebased, with ADR 5374's test and this filter) walked with all 36
figures judged under the load ceiling of 32. It exited 101 with three outside, and printed all
three: `issue14415.pdf` p1 `turn` 64.98 (to 41.00), `seventh` 58.83 (to 37.90) and `step` 23.26
(to 17.60). All three figures of one page are high, `step` among them, and the A/B's children at a
load of 32 or under read `turn` 36.9 to 93.7 on either arm. So the page is slow on main whatever
2640 did. What is owed is ADR 5269's shape on this page: an A/B of main against `47774d3f`, the
train's last walk that held the row.
