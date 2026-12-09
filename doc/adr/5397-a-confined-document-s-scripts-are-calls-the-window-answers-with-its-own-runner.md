# 5397 — A confined document's scripts are calls the window answers with its own runner

Session 2649. Status: **accepted, built**: ADR 5382's decision, in its order. It moves no ledger row.
Code: `crates/viewer-confined/src/relay.rs`, `crates/viewer-confined/src/window_runners.rs`,
`crates/viewer-confined/src/protocol/script_calls.rs`, `Confined::receive` in
`crates/viewer-confined/src/lib.rs`, `pdf_script::Request::event`, `pdf_script::Outcome::finished_as`
and `pdf_script::wire::{encode_resumed, decode_resumed}`. Tests: `crates/viewer-confined/tests/scripts.rs`,
`crates/viewer-confined/src/protocol/tests/script_calls.rs`. Context: ADR 5382, ADR 1609 (the deadline and
the respawn), ADRs 1627 and 1628 (a question held in the worker), ADR 4301 (`handle_all`).

## Decision

**Three wire additions, one `MAGIC` move** (`PDFVCF22` to `PDFVCF23`):

1. **The level as a command.** `Command::Scripts` at `ask` and at the two levels that run crosses as
   `SCRIPTS_ASK` and `SCRIPTS_RUN`, the arm and nothing of the runner maker. The worker decodes either as
   the same arm holding `relay::Relays`, which hands each document a `Relay` numbered from one sequence
   for the worker's life. `Confined` keeps the maker the command held (`WindowRunners::told`).
2. **The run and its result.** `FRAME_SCRIPT` from the worker carries the relay's number, a call tag and
   the call; `FRAME_SCRIPT_ANSWER` from the window carries the tag and the answer. A run's event crosses
   as `pdf_script::Request::of(event, 0, 0)` in `pdf_script::wire`'s bytes and its result as that
   wire's outcome, the bytes the script worker itself is sent and answers with. `Confined::receive`
   answers each call on the courier's thread, as `Host`'s broker is called, and reads on for the
   command's answer.
3. **The question's calls.** `waiting`, `take_resumed`, `take_question`, `answer` and `withdrawn` are
   tags of the same frame, answered by the runner and the desk the maker made for that number.

**Where this departs from ADR 5382's wording, and why.** The window's runner is a `ScriptRunner`, which
takes a `ScriptEvent`, not a `Request`; so the window rebuilds the event with `Request::event`,
`Request::of`'s inverse beside it in `pdf-script` (the selection back to bytes by the one
`byte_offset`, `keyDown` read back as the arrows), and the runner builds its own request from it at its
own moment. The moment crosses as zero and is not read. A result crosses as the outcome
`Outcome::finished_as` makes of it: a finished run whose notes are the result's report, so
`Outcome::result` gives back the same result.

**Bounds.** The worker reads at most 16 MiB of answer (`relay::MOST_ANSWER`). The window makes a runner
only at a number's first run, and at most 64 at once (`window_runners::MAX_RUNNERS`): a worker naming
more numbers is asking for processes, and is refused by name. A call the window cannot read is answered
with a refusal, which the relay puts in the run's report. `handle_all` goes one command at a time while a
level that runs or asks is held, because a call's answer written behind commands already sent would be
read by the relay as the next command.

**What a failed call means.** A call that cannot be asked is a socket that has failed. The worker's
answer to the command fails next and the window restarts the worker, so meanwhile the call answers as
a runner that holds nothing; a run says why it did not run.

## Consequences

- At `on` a calculation through the worker equals the in-process viewer's form; an endless calculation is
  killed at `DEADLINE` by the window's runner with the in-process sentence; after `MAX_DEATHS` losses the
  next trigger reads "scripts stopped running for this document"; at `off` the worker makes no call.
  Each test failed under a plant and passed once it was reversed (record 2649).
- While a level that runs is held, every command costs each scripted document three calls
  (`take_resumed`, then the desk's `withdrawn` and `take_question`), and a batch the courier sends goes
  one command at a time. Neither cost is measured yet; `doc/todo/15` names both.
- A form's scripts (ADR 2545) stay named until `Form`'s callbacks have a wire; a script's console and
  beep are still named by the confined GTK window rather than served.
