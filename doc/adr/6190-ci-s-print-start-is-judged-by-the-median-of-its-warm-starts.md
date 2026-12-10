# 6190 — CI's print start is judged by the median of its warm starts, over a band of fourteen

Session 2748. Status: **accepted and built** (`confined::band::median`, `examples/start_band.rs`,
`doc/checks/print-start.toml`'s `github-windows-latest` row).
Context: `doc/questions/A2223` (option 3 with option 1's band); ADRs 5198, 5223, 5661; principle 2.

## Context

Main's `print-windows` job failed on one figure of one start: run 48526755682's second warm start
took 0.661 ms in `profile` against the row's 0.32 .. 0.61, on a tree whose start path was the one
that read 0.527 four hours before. ADR 5223's rule 4 failed a run where *either* warm start was
outside, so one slow runner of GitHub's pool was a red merge, and each one was a widening question.

## Decision

1. **The row is retaken by ADR 5223's rule 3 over the fourteen warm starts** of the seven runs
   Q2223 tabulates: profile 0.32 .. 0.80, created 1.56 .. 3.68, hello 2.71 .. 6.36 (the smallest
   × 0.85 and the largest × 1.20 of each: 0.387, 0.661; 1.837, 3.059; 3.191, 5.294).
2. **The judge reads the median of the starts it is given, figure by figure**, and replaces rule 4's
   "fails where either is outside". Each start is still printed against the band, so the reading is
   on the log; only the median passes or fails. Figure by figure, because each figure is banded on
   its own and a start slow in one stage is not slow in the others.
3. **Of two starts the median is their mean.** One start slow enough to carry the mean past the band
   still fails, and two slow starts fail: what the gate stops judging is a single start's spread,
   not the worker.

## Consequences

- `confined::band`'s test holds two starts, one inside and one outside, passing by their median;
  two outside failing; and an odd count taking each figure's middle.
- The notebook's row is judged the same way when the judge is run by hand over its starts.
