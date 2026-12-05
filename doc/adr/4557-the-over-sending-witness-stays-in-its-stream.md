# 4557 — The over-sending witness stays in its stream, so its host sees the over-send

Session 2540. Status: **accepted**. Refines ADR 3502 (the stream witness).

## Context

`stream-witness`'s `a_worker_that_over_sends_is_ended` failed on CI's Linux runner with
`Err(Transport(WorkerDied { detail: "exited with status 1" }))` where it expects
`StreamError::Violation`, and passed every time here. Read from the code, the test held two
faults that raced:

1. The worker, in `Mode::OverSend`, writes its forty one-byte items at once — six hundred bytes,
   which the pipe takes whole — and then **returned to its request loop**.
2. The host opens the stream with a window of two and a frames budget of four. After items 0 and
   1 it grants two more (`CREDIT`, kind 244). The worker reads that grant as a request, finds no
   answer for kind 244 — the runner's log prints "a frame of kind 244, which this worker does not
   answer" — and exits with status 1.
3. The host reads items 2 and 3, which were granted, and then owes the worker a `STOP`. Only after
   writing it does it read item 4, the item nobody granted, which is the violation.

Whether the host sees the violation or the death is which of two things happens first: the
worker's exit closing its input, or the host's two reads and its write of the stop. Here the host
wins; on a two-core runner, where the worker's exit runs beside the host's reads, the write met a
closed pipe and `Host::explain` reported the death, as it should. Neither Landlock's absence on
the runner, its kernel nor the section hook (ADR 4537) enters: the worker exits by its own
`ExitCode::FAILURE`, and the hook is never reached by a stream.

A host holding each item 50 ms reproduces the runner's result on every run here.

## Decision

1. **The over-sender stays inside its stream** after sending, reading the grants and the stop it
   ignores (`stream::read_control`) until the host ends it. That is the worker the test is about —
   one that disregards its credit while it is alive — and it leaves one fault in the test rather
   than two racing.
2. **The test holds each item 50 ms**, as a slow host would, so the worker has long finished
   sending and reading by the time the host reaches the item it did not grant. The race's worst
   case is the one every run takes, and the one-line hold is the reproduction kept as a guard.

The transport is unchanged: a worker that over-sends and then dies is a death, and a host that
reports the first fault it meets is reporting truly.

## Consequences

The test costs 200 ms more. With the hold and the fix it passed 40 of 40 runs, and 20 of 20 on
one CPU (`taskset -c 3`); with the hold and without the fix it failed 11 of 11, each with the
runner's `WorkerDied`. On the runner it passed (run 47496759832).
