# 5486 — A batch crosses at once, and the worker holds what was written ahead of an answer

Session 2660. Status: **accepted, built**: `doc/todo/15`'s relay item, its second half (ADR 5447 named
it). It moves no ledger row. Code: `confined_transport::link`'s `ahead` module, `Link::answers`, the
port's `answer_header` and `exchange_with_the_host_holding`; `Relay::ask` in
`crates/viewer-confined/src/relay.rs`; `Confined::handle_all` in `crates/viewer-confined/src/lib.rs`.
Instrument: `crates/viewer-confined/examples/relay_cost.rs`, which gains the arm "four scrolls one at
a time". Tests: `a_batch_crosses_at_once_and_the_calls_inside_it_are_answered` in
`crates/viewer-confined/tests/scripts.rs`, `held_frames_read_back_in_order_across_any_split` in
`link.rs`. Context: ADRs 4300, 4301, 5397, 5416, 5447.

## Decision

**Every read the port makes for an answer holds, whole and in order, each frame of another kind that
the host wrote before it**, with whatever descriptor came beside it, and the worker's own reader
(`Link::stdin`) takes the held frames before the socket's next byte. The port reads through
`Link::answers`, which reads past them. So the stream the worker's loop reads is the stream the host
wrote, with the answers lifted out of it. What is held is bounded (`ahead::MOST`, 64 MiB): past it the
exchange fails by name, the worker's answer fails next, and the window restarts the worker, as for any
socket that has failed (ADR 5397).

`exchange_with_the_host_holding` names the kinds that answer: the relay's are `FRAME_SCRIPT_ANSWER`
and `FRAME_REFUSAL`. `ask_the_host`'s is `RESOURCE_ANSWER`, and it holds too: before this, a face asked
for while frames written ahead stood in the socket read the next frame's header as its answer, said
*nothing offered*, and left the worker's loop reading the middle of a frame. `exchange_with_the_host`
keeps its meaning — any frame answers — for a worker that leads the conversation
(`pdf_transform::confined`), whose host writes nothing it was not asked for.

**`handle_all` writes a batch at once whatever level is held**, and goes one command at a time only
where the batch itself sets the level (`Command::Scripts`): this side answers each call with the
runners of the level last told, so a call from a command before the change would be answered by the
level after it. `WindowRunners::may_be_called` had no other reader and is gone.

## The measurement

`relay_cost`, release build, 400 rounds, three runs on this VM beside the other lanes. Medians in ms,
"one at a time" being four `handle` calls — what `handle_all` did while a level that runs was held:

| | `off` | `on`, no run yet | `on` after a run |
|---|---|---|---|
| a batch of four scrolls | 0.060 to 0.082 | 0.076 to 0.081 | 0.062 to 0.092 |
| four scrolls one at a time | 0.059 to 0.083 | 0.077 to 0.083 | 0.062 to 0.090 |

**The batch saves nothing measurable here**, at any level — at `off` too, where `handle_all` has always
written at once. ADR 5447's 0.14 to 0.31 ms for the batch was the load of its hour: no arm makes a call
after a run now (ADR 5447's own change), and a scroll's exchange is short enough that the wait ADR 4301
saves for an open does not show for it. **The change is kept for what it makes true rather than for
time**: a batch means one thing whatever the reader's level, and a port read no longer loses the
conversation to a frame written ahead of its answer. Neither is a speed claim, and none is made.
