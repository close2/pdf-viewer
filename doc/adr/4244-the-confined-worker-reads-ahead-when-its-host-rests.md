# 4244 — The confined worker reads ahead when its host rests

Session 2452. Status: **implemented**. Context: `doc/questions/A1203`; ADR 4227; ADR 2017 (a
frame kind that is not `viewer-core`'s vocabulary: `FRAME_ROUTE`); ADR 0241 (the worker's
process); ADR 4243 (the other windows).

## Context

In the confined arrangement the core runs in the worker, so the worker is the core's host and
the read ahead is its to run. But only the window knows when it rests, and every frame on the
pipe is an answer to a host's message: the worker tells the host nothing unasked.

## Decision

**Two frame kinds, the next free codes: `FRAME_READ_AHEAD` (7) and `FRAME_CANCEL_READ_AHEAD`
(8)**, neither a `Command`, for `FRAME_ROUTE`'s reason: the core hands a read ahead out by a
method, because its thread is a host's (rule 4). The greeting moves to `PDFVCF19`.

- `FRAME_READ_AHEAD`, no payload: the worker hands out the core's read ahead, runs it on a thread
  of its own, and answers at once with one byte — `Ahead::Nothing`, `Started` or `Reading`
  (`Confined::read_ahead`). `Nothing` after `Started` says the page is read and kept.
- Every frame of any kind first takes in a read that has ended, so the turn that follows finds
  its page read; a command that comes first cancels it in `Viewer::handle`, and its result is
  dropped when taken in.
- `FRAME_CANCEL_READ_AHEAD`, no payload: `Viewer::cancel_read_ahead`, answered by an empty events
  frame (`Confined::cancel_read_ahead`), for a host that wants the processor back without a
  command.
- The thread reads under no `Progress`: a reading relayed from it would arrive inside whatever
  exchange the host is in, as a figure for a page nobody asked for.
- **The thread is unnamed.** `std::thread::Builder::name` sets the name by a `prctl` the
  confinement forbids, and the worker died of it (`SIGSYS`) the first time this ran.
- `quorra-confined` tells the worker once per command sent, where its loop is about to wait with
  nothing owed (`Host::tell_the_worker_it_rests`).

## Consequences

- `protocol::tests::frames::a_read_ahead_and_its_cancel_cross_and_its_answer_round_trips` and
  `tests/confined.rs::the_worker_reads_the_next_page_ahead_and_keeps_it` hold both.
- A host and worker of different builds refuse each other at the greeting, as every protocol
  change makes them.
