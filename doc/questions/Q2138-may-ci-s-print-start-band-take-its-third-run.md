# Q2138 — May CI's print-start band be recomputed over its three runs?

Asked by round 2638. **Blocked**: the round-2624 to round-2635 stack merges when CI's
`print-windows` job is green, and that job is red on one figure.

## The situation

`doc/checks/print-start.toml`'s `github-windows-latest` row was taken from one run, 48170096597
(two warm starts), and ADR 5223 says a band is moved only with a reading that says why and widened
only with the owner's word; its rule 6 expected the next run outside it to be read against these.
Three runs have now reached the start's loop, the second and third starts of each judged:

| run | tree | profile ms | created ms | hello ms |
|---|---|---|---|---|
| 48170096597 | round 2627 | 0.503, 0.488 | 2.575, 2.507 | 4.546, 4.324 |
| 48196934793 | round 2631 | 0.491, 0.488 | 2.338, 2.348 | 4.117, 4.066 |
| 48214178139 | round 2635 | 0.537, 0.498 | 2.535, 2.342 | 5.446, **5.521** |

The row's `hello_ms` is 3.67 .. 5.46, and 5.521 is 0.06 ms past it. `hello` is the program loaded
and its layers read back. Round 2635 changed nothing on that path that a reading names: the pipes
are the standard library's again (the `CreatePipe` attempt was backed out, ADR 5289), the read-backs
moved into `windows-sandbox` unchanged, and the one new statement is an atomic store
(`set_isolation`). `profile` and `created`, measured in the same process a moment earlier, did not
move; a runner's disk and its antivirus reading a new image are what `hello` holds and they do not.
So round 2638 reads it as the runners' spread, which one run's two starts could not show.

## The question

1. Recompute the row by ADR 5223's rule 3 over all six warm starts: `profile_ms` 0.41 .. 0.65,
   `created_ms` 1.98 .. 3.09, `hello_ms` 3.45 .. 6.63. Every band widens or stays.
2. Keep the row, and judge the median of the second to sixth starts rather than the second and third
   each: one slow start on a shared runner fails nothing, and the band stays one run's.
3. Keep both; the job stays red until a cause in the tree is found.

Recommended: 1 — it is the rule the row was made by, over the readings that now exist, and the
notebook's row (fifteen starts in two readings) was taken the same way.
