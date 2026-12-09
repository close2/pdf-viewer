# Q2153 — May CI's print-start band be taken over its four runs, low end included?

Asked by the orchestrator, 2026-12-09. **Blocked**: the Windows print stack (rounds 2624 to 2648)
merges when CI's `print-windows` job is green, and that job is red because a runner was *faster*
than the band.

## The situation

`doc/checks/print-start.toml`'s `github-windows-latest` row is still the one run 48170096597 gave
(two warm starts), and ADR 5223 says only the owner widens a band. A2138's measurement found and
removed the one cause in the tree (ADR 5349), and run 48267884990 then read inside the row. Run
48288009995 (`ci/round-2648-1`) read every stage *below* it:

| run | tree | profile ms | created ms | hello ms |
|---|---|---|---|---|
| 48170096597 | round 2627 | 0.503, 0.488 | 2.575, 2.507 | 4.546, 4.324 |
| 48196934793 | round 2631 | 0.491, 0.488 | 2.338, 2.348 | 4.117, 4.066 |
| 48267884990 | round 2643 | inside | inside | 4.02, 4.17 |
| 48288009995 | round 2648 | **0.399, 0.387** | **1.974, 1.837** | **3.248, 3.191** |

All three stages moved down together by about a fifth, which is the processor of the runner GitHub
assigned and not a change on the start's path (round 2648 touched the ring and the transform
worker, neither of which the print worker's start reaches). A floor exists to catch a start that
measured nothing; a runner that is simply quicker is not that. (Run 48214178139's high reading is
left out: its cause was in the tree and is gone.)

## The question

1. Recompute the row by ADR 5223's rule 3 over the eight warm starts of the four runs whose tree
   had no cause on the path. Both ends widen; the notebook's row was taken the same way.
2. Keep the ceiling as it is and drop the floor to a fixed "measured nothing" bound (say a tenth of
   the row's low end), since only a slow start is a regression a person feels.
3. Keep the row, and the job stays red until the runner pool settles.

Recommended: 1 — the band was always one runner's; four runs show the pool's spread both ways, and
rule 3 is how every band here is made. 2 is the smaller change if a floor is not wanted at all.
