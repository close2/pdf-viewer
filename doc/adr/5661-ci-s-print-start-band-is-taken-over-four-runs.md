# 5661 — CI's print-start band is taken over the eight warm starts of four runs

Session 2682. Status: **accepted**.
Context: ADR 5223 (the confined print's start held to a band per machine; rule 3, the clock rule;
rule 6, a start outside is read before the band moves), the owner's `doc/questions/A2153`.

## Context

`doc/checks/print-start.toml`'s `github-windows-latest` row was rule 3 over the two warm starts of one
run, 48170096597. Run 48288009995 read `profile` at 0.399 and 0.387 ms against a floor of 0.41, and
its `created` and `hello` were a fifth below the other three runs' too: a faster runner from GitHub's
pool, not a change in the worker, whose `served` fell with the rest. ADR 5223 rule 6 asks for that
reading before a band moves, and widening one takes the owner's word; A2153 gave it: rule 3 over the
eight warm starts of the four runs, both ends.

## Decision

The second and third starts of 48170096597, 48196934793, 48267884990 and 48288009995 (the
`print-windows` job's log, `worker start 2` and `worker start 3`):

| figure | smallest | largest | band (× 0.85, × 1.20, outwards to a hundredth) |
|---|---|---|---|
| `profile_ms` | 0.387 | 0.507 | 0.32 .. 0.61 (was 0.41 .. 0.61) |
| `created_ms` | 1.837 | 2.575 | 1.56 .. 3.09 (was 2.13 .. 3.09) |
| `hello_ms` | 3.191 | 4.546 | 2.71 .. 5.46 (was 3.67 .. 5.46) |

The row's comment names the four runs. The upper ends are the first run's and did not move.

## Consequences

The band now holds the pool's spread as four runs saw it, and the floor of each figure is one fast
runner's. A run below it again is read under rule 6 before the band moves; a fifth reading is added
by recomputing over all the starts the comment names, never by moving one end alone.
