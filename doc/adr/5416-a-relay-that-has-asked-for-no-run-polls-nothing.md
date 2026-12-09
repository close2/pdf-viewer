# 5416 — A relay that has asked for no run polls nothing

Session 2651. Status: **accepted, built**: `doc/todo/15`'s fourth item, measured and halved. It moves no
ledger row. Code: `Relay::polled` in `crates/viewer-confined/src/relay.rs`. Instrument:
`crates/viewer-confined/examples/relay_cost.rs`. Test:
`at_on_a_document_whose_scripts_have_not_run_is_polled_without_a_call` in
`crates/viewer-confined/tests/scripts.rs`. Context: ADR 5397 (the relay and the two costs it named).

## The measurement

`relay_cost` opens a two-page form whose one script is a calculation nothing commits, at `off` and at
`on`, through the worker, and times a page turned, a key typed into a field and a batch of four scrolls,
400 rounds each, three runs, release build, on this VM under the other lanes' load. Medians in ms:

| | `off` | `on`, ADR 5397 | `on`, this decision |
|---|---|---|---|
| a page turned | 0.09 to 0.14 | 0.27 to 0.56 (6 calls) | 0.10 to 0.12 (0 calls) |
| a key typed into a field | 0.63 to 0.65 | 0.88 to 1.12 (6 calls) | 0.68 to 0.83 (0 calls) |
| a batch of four scrolls | 0.07 to 0.08 | 0.51 to 1.10 (12 calls) | 0.14 to 0.24 (0 calls) |

It showed: a turn at `on` cost three to five times a turn at `off`, every call a round trip on the
socket. ADR 5397 counted three calls a command; the viewer polls after a command's work and again after
its answer, so a turn makes six.

## Decision

**A relay that has not asked for a run answers its polls itself.** The window makes a runner only at a
number's first run, and answers `waiting`, `take_resumed`, `take_question`, `answer` and `withdrawn` on a
number that has none as a runner that holds nothing (ADR 5397). Until a relay has asked for a run, then,
it knows every poll's answer, and `Relay::polled` gives it — `T::default()`, which is that answer — with
no call. The flag is set before a run's call, so a run whose call fails leaves the polls asked.

**This is exact, not a heuristic**: no answer a relay gives differs from the one the window would have
given, and nothing reads a clock.

## What it leaves, named in `doc/todo/15`

- **After a document's first run, every command polls again**, six calls a turn. Knowing that a runner
  holds nothing after a run needs the window to say so with each answer, which is a wire change and a
  reading of the runner's question and resume states that this round did not make.
- **A batch still goes one command at a time** (0.14 to 0.24 ms for four against 0.05 to 0.08): a call
  can come from any command, so the window cannot pipeline while a running level is held. Pipelining
  needs the worker to hold a command that arrives while a call waits for its answer.
