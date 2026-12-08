# 5222 — The `print-windows` job builds every example it runs in one set, and its ceiling is read

Session 2627. Status: **accepted and built** (`.github/workflows/ci.yml`'s `print-windows` job).
ADRs 5086, 5199, 5197.

## Context

Round 2624 made the confined worker the default, so `ci/round-2624-1` (run 48159292432) was the
first run to print every fixture through it. That step passed: all 23 reports named the job object,
win32k refused and the container, and every check 3 held. The job failed anyway: it was cancelled
at its 30-minute ceiling inside the confinement step, as `ci/round-2619-2` (run 48145334954) was.
Both logs show the same thing. The first build took 12.6 and 13.5 minutes, the C ABI's 9.2 and 9.3,
the fixtures 2. Then the confinement step ran its own `cargo build --release -p print-windows --bin
quorra-print-worker --example confinement_probe --example confinement_worker`, and the tiled-path
probe's step ran another. Cargo resolves features over the packages one invocation names, so
`-p print-windows` alone is a different set from the first build's `-p pdf-sandbox -p
print-windows`, and it recompiled `pdf-font`, `pdf-model`, `viewer-core` and `print-windows` and
relinked under fat LTO: 4 minutes and more in the confinement step, 3 in the probe's. The ceiling's
own comment called it "a first estimate, not a reading".

## Decision

1. **The first build builds every example a later step runs**: `confinement_probe`,
   `confinement_worker`, `tiled_path_probe` and `start_band` (ADR 5223) join its set, and the two
   later builds are gone. The C ABI's build stays a step of its own, as ADR 5086 keeps each step's
   failure apart from the others.
2. **The ceiling is 45 minutes**, read from those runs: their steps add up to about 29 minutes
   without the rebuilds, and the ceiling is half again that, which the comment above the job now
   says with the run numbers.

## Consequences

- Round 2624's merge waited on this: its only CI failure was the cancelled step.
- A step that needs a new example adds it to the first build. A `cargo build` inside a later step
  rebuilds the graph under other features, and on this job that costs minutes.
