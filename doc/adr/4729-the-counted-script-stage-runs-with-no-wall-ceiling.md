# 4729 — The counted script stage runs with no wall ceiling

Session 2563. Status: **implemented**. Context: ADRs 3934 (the count), 1590 (the budget's numbers), 1602 and
3469 (the open sequence's deadline, and the corpus walk that lifts it for the same reason), 4730.

## The defect

`pdf-script-worker`'s example `script_first_run` made the launch gate's counted first run under
`Budget::FIELD_EVENT`, whose `wall` is 100 ms. The engine reads the clock between fixed slices of its own steps
(`engine/mod.rs`'s `evaluate`, `engine/jobs.rs`), so *how often* it reads it is a function of the script, and
*what the clock decides* is only whether the run stops at that slice. Under callgrind a run takes some fifty times
its native time, and on a machine at a load of forty more again: the first run of `bug1815476.pdf` crossed 100 ms
and ended `Exceeded(Wall)`, the example printed `finished=0`, and the gate failed — twice in three runs in record
2558, four times in two days. Reproduced in this session: the HEAD example under 48 bounded busy loops (load 49 to
61 on 32 cores) read `finished=0` six times in six; unloaded it read `finished=1`.

The open sequence's own deadline, `MAX_SEQUENCE_TIME` (one second), did the same to the line's `runs`: the same
loaded runs counted one or two of the three scripts a reader's machine runs. It never decided the figure, which is
the first run alone, but it made the printed line a function of the load.

## The decision

The example runs with the worker's budget and its wall ceiling lifted, `Duration::MAX`, and holds the open
sequence to `Duration::MAX` (`ViewState::hold_sequences_to`, the corpus walk's own construction, ADR 3469). Every
other ceiling stays — steps, loop iterations, recursion, stack, elements, string units, buffer bytes, nesting,
depth — so a script that would not end still ends, at a step count no machine moves. No wall-clock deadline is
left on anything that decides the count, and none needs arguing.

**The lifted ceiling is passed through `std::hint::black_box`.** With `Duration::MAX` as a compile-time constant the
optimiser may fold `elapsed > MAX` to false and drop the clock reads before it; the run would then count fewer
instructions than the worker executes. Unloaded, the constant build read 2 952 171 instructions in the collected
function where HEAD read 2 953 957, and the `black_box` build reads 2 953 984 unloaded, `finished=1` and `runs=3`, and the same under 48 busy loops.

## What it costs

A counted run no longer tests the worker's wall ceiling, which it never did deliberately: the ceiling's behaviour
is `pdf-script`'s own tests' (`Exceeded::Wall`), and the clock figures `script_first_run_ms` still time the
worker itself, confined, with its ceiling in place. The band on `opt_demo.pdf`'s count is unchanged.
