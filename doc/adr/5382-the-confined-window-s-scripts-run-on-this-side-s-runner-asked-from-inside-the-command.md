# 5382 — The confined window's scripts run in this side's runner, asked from inside the command

Session 2647. Status: **accepted, not built**: the order it is built in is `doc/todo/15`'s first row.
It moves no ledger row. Context: CLAUDE.md's JavaScript exclusion, RFC 0008 sections 6.3, 6.6 and 6.8,
ADR 1609 (the script worker, its deadline and its respawn), ADR 1616 §6 (the confined window pinned to
`off`), ADRs 1627 and 1628 (a question held in the worker), ADR 2545 (a form's scripts), ADR 0880
(a confined worker's request to its host), ADR 5006 (what each unserved event already has on the wire).

## Context

The in-process window hands its viewer `viewer_host::scripting(level)`: at `off` nothing, at `on`,
`warn` and an answered `ask` one `pdf_script_worker::ScriptWorker` per document. That client starts the
confined `pdf-script-worker` at the document's first trigger, kills it at `DEADLINE`, starts another
after a loss and replays the fields and the library scripts into it, stops after `MAX_DEATHS`, and holds
a script's question in the worker.

The confined window's viewer is in `pdf-view-worker`, and three facts decide where its runner can be:

1. **The view worker cannot start a process.** `pdf_sandbox::lockdown_linux` lists no `execve`, `fork`
   or `vfork`, and `clone` passes only with `CLONE_THREAD`. A runner that spawns, as `ScriptWorker`
   does, ends the view worker at its first trigger.
2. **Nor should it hold one's deadline.** `kill` is not on its list (`tgkill` is, for its own abort),
   so a script worker handed to it as a descriptor would need a second process-killing call admitted
   to the process that reads the document's bytes, which is the direction principle 3 forbids.
3. **The runner must be the in-process window's**, so that the four levels, `warn`'s sentence, the
   deadline, the respawn and the death bound are one implementation (ADR 1616 §1, CLAUDE.md principle 4).

## Decision

**The runner stays on this side, and the view worker's viewer is handed a runner that asks it.**

- `Command::Scripts` crosses as the level, not as a runner. The view worker builds a
  `viewer_core::Scripting` of the same arm whose `ScriptRunners` makes a relaying runner per document,
  numbered. `Ask` keeps its `Withheld` runner and its question in the view worker's `viewer_core`, as in
  process, and the answer already crosses as `Command::AnswerScripts`.
- **A run is an exchange inside the command.** The relaying runner's `run` sends a frame of a new kind,
  the document's number and `pdf_script::Request::of(event)` in `pdf-script-worker`'s wire, through
  `confined_transport::link::exchange_with_the_host`, and blocks for the `ScriptResult`. The view
  worker's command loop already marks its exchanges (`while_the_host_waits`), so the request is asked
  only while the host waits on that command.
- **This side answers it in the courier's exchange.** `viewer_confined::Confined` takes the frame where
  it reads a reply, as `Host::offer`'s broker is called: it hands the decoded event to the runner
  `viewer_host::scripting(level)` made for that document, writes the result back, and reads on for the
  command's reply. The courier thread is the one already blocked on the worker, so GTK's thread waits on
  nothing (ADR 5005).
- **The budgets are the in-process ones.** The script runs in `pdf-script-worker`'s confinement under
  its address-space ceiling, its `DEFAULT_WALL` and `DEADLINE`, started and killed by this side. The view
  worker adds no budget of its own: a run that this side's runner stops answers like any refused run.
- **A script reaches only this document's fields and this viewer's state**, as in process: what crosses
  to the script worker is `Request`, which is the fields, the document state and the window's view the
  view worker's `ViewState` gathered; what comes back is `ScriptResult`, whose edits the view worker's
  `ViewState` applies. Nothing else is on either wire.
- `waiting`, `take_resumed` and the `ScriptAsks` desk relay the same way, each a frame kind answered by
  the same runner; `run_form_script` stays the trait's default (a form script is named, not run) until
  ADR 2545's `Form` callbacks have a wire of their own.

## Consequences

- Three wire additions in `viewer-confined` (`MAGIC` moves once): the level as a command, the run and
  its result, the question's three calls.
- Tests through the worker at `on`: a calculation equals the in-process value; planted, a script that
  loops is killed at `DEADLINE` on this side and the field keeps its value; a script that kills its
  worker four times stops scripts for the document with the in-process sentence; at `off` no process
  starts.
- Not built this round: the round's wall went to the flaky wait first (ADR 5381), and the relay is the
  three wire additions, the courier's answering and the tests together, which no part of ships alone.
