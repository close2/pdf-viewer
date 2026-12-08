# 5223 — The confined print's start is held to a band per machine

Session 2627. Status: **accepted and built** (`doc/checks/print-start.toml`,
`confined::band`, `examples/start_band.rs`, the `print-windows` job's confinement step). Principle
2; ADRs 5198, 5199, 5221, 5222.

## Context

ADR 5198 put the start's stages in the report and left them ungated until CI's spread was known.
A print's start is latency the person who pressed print waits through, and since ADR 5199 every
print on Windows pays it.

## Decision

1. **The bands are a file of their own, `doc/checks/print-start.toml`, one row per machine**, in
   `doc/checks/launch-path.toml`'s shape: `figure = low .. high` lines, and `none` for a figure not
   yet taken. A clock is a claim about a machine, so a machine with no row fails the judge and is
   never judged against another's row. That is the rule `doc/checks/machines/` keeps for the launch
   path. The runners' processors differ from run to run, so the row is named for the runner image,
   not for a processor fingerprint.
2. **Three figures**: `profile_ms`, `created_ms` (the profile included) and `hello_ms`. `served` is
   the document's work and is not banded.
3. **The rule is the launch path's clock rule**: the smallest warm start × 0.85 to the largest ×
   1.20, rounded outwards to a hundredth. A first start after a new link is never judged, because
   the antivirus reads the image once (ADR 5198).
4. **The judge is `confined::band`**, parsed and unit-tested on every system, and
   `examples/start_band.rs` runs it over the `worker` objects it is given. CI's step gives it its
   second and third starts and fails where either is outside.
5. **The notebook's row** comes from fifteen warm starts in two readings. Its first five alone gave
   `created_ms` 5.48 .. 8.64, and that band failed the second reading's second and third starts after
   its link (9.2 and 9.3 ms, every later one 6.6 to 7.2). Those are the positions CI judges, so the
   row takes all fifteen.
6. **CI's row is `none`** until a run reaches the start's loop; no run has (ADR 5222). Until then
   the step prints its figures and judges nothing. The next round that reads a run with them takes
   the row by rule 3. Moving a band takes a reading that says why, and widening one takes the
   owner's word.
