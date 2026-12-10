# Q2223 — May CI's print-start band be retaken over the runs since A2153?

Asked by round 2722, 2026-12-10. **Blocked**: main's `print-windows` job (run 48526755682, on
83bec5871) is red on one figure, and ADR 5223 says only the owner widens a band.

## The situation

The job's one gate failure is `start_band`: the second warm start's `profile` took 0.661 ms against
`github-windows-latest`'s 0.32 .. 0.61. Every other stage of both warm starts read inside its band,
and the glyph-run probe's "marked fill … printed [255, 255, 255]" lines in the same log are a report
step that exits 0 — they read identically at 01dd45c78 (run 48486115553), whose job passed, so they
are the driver's standing behaviour and not this failure.

Nothing on the start's path changed: `git diff --stat 01dd45c78 83bec5871 -- crates/print-windows`
is empty, and `profile` is the AppContainer profile's lookup in Windows itself. The readings since
A2153's four runs (rows 1 to 4 are A2153's):

| run | tree | profile ms | created ms | hello ms |
|---|---|---|---|---|
| 48170096597 | round 2627 | 0.503, 0.488 | 2.575, 2.507 | 4.546, 4.324 |
| 48196934793 | round 2631 | 0.491, 0.488 | 2.338, 2.348 | 4.117, 4.066 |
| 48267884990 | round 2643 | inside | inside | 4.02, 4.17 |
| 48288009995 | round 2648 | 0.399, 0.387 | 1.974, 1.837 | 3.248, 3.191 |
| 48451507416 | 47c9e9326 | 0.425, 0.403 | 2.009, 2.042 | 3.428, 3.451 |
| 48486115553 | 01dd45c78 | 0.534, 0.527 | 2.454, 2.955 | 4.333, 4.391 |
| 48526755682 | 83bec5871 | 0.508, **0.661** | 2.457, 3.059 | 4.138, 5.294 |

One start of one run is a fifth above the previous highest, with its `hello` (5.294) also the
highest yet, on a tree whose start path is the one that read 0.527 four hours earlier: a slow runner,
not a change in the worker.

## The question

1. Retake the row by ADR 5223's rule 3 over the fourteen warm starts above: profile 0.32 .. 0.80,
   created 1.56 .. 3.68, hello 2.71 .. 6.36.
2. Keep the row; the job stays red on such a runner, and each red run is re-run.
3. Keep the ceiling a band but judge the median of the two warm starts rather than each start, so one
   slow start on a shared runner does not fail a merge while two do.

Recommended: 3 with 1's band, or 1 alone — the band was always the pool's spread, and one start in
fourteen is what the pool does; 3 is the change that stops the next widening question too.
