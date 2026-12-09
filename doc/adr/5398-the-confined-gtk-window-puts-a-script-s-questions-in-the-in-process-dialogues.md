# 5398 — The confined GTK window puts a script's questions in the in-process dialogues

Session 2649. Status: **accepted, built**. It moves no ledger row. Code:
`crates/viewer-gtk/src/confined/scripts.rs`, `crate::host::script_window` in
`crates/viewer-gtk/src/host/questions.rs`. Context: ADR 5397 (the relay), ADR 1616 (*ask*'s question),
ADRs 1628 and 1643 (a script's question and its withdrawal), ADR 5102 (`question_window` shared).

## Decision

The confined window's opening already sent `Command::Scripts(viewer_host::scripting(level))`, and at a
level other than `off` the courier's whole opening batch was refused as uncarried. It now crosses (ADR
5397), so the reader's `--scripts` word takes effect.
Of what the worker's viewer then raises:

- `Event::AskingToRunScripts` is put by `question_window` in `viewer_host::asked_to_run_scripts`' words
  and titled as `Asked::Scripts`; the answer is said by `viewer_host::scripts_answered` and sent as
  `Command::AnswerScripts`, which is what `viewer_host::native_window` does for every native window.
- `Event::ScriptAsking` is put by `script_window`, the in-process window's dialogue made a free function
  as `question_window` was for ADR 5102. Its answer is `Command::AnswerScript`, a close is
  `ScriptAnswer::dismissed`, and a tick of no time at `script_asks::wake_after` lets the viewer ask
  whether it was withdrawn.
- `Event::ScriptQuestionWithdrawn` brings the dialogue down, marked answered first.

`Event::Console` and `Event::Beep` stay unserved and named, in `doc/todo/15`'s order.

## Consequences

The in-process window's `ask_for_a_script` is now `script_window` and its own state, so both windows
show one dialogue. `--confined` stays off by default: the archival conversion and the fresh copy are
still the in-process window's.
