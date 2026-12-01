# 4198 — A stopped sheet is read from its state, not from a clock

Session 2440, a fix round. Status: **implemented**. Context: review 2392-Q04, ADR 0668.

## Context

`sheet_drawing`'s test asserted a 200 ms calibration, a 50 ms start, and a stop answered within
100 ms. Under a loaded nextest the stop bound failed and the test passed alone: the verdict was the
machine's load, not the code's. Q04 asks that a printed sheet be drawn off the toolkit's thread and
be stoppable from it; it states no latency.

## Decision

The page states a hundred thousand fills of the sheet at 300 dpi, minutes of drawing anywhere, and
the test reads two states: `start` returns a sheet with no answer yet (it cannot have drawn on the
calling thread), and after `stop` the answer is `Drawn::Stopped`, which only an interrupted draw
gives. No wall-clock bound is asserted; a stop that never took effect still fails, as `Drawn::Drawn`
after the draw ends.

## Consequences

The test no longer spends a calibration draw. It ran ten times under a loaded suite.
