# 5445 — The confined window sounds a script's beep and says its console as the in-process window

Session 2655. Status: **accepted, built**: `doc/todo/15`'s first item. It moves no ledger row. Code:
`ConfinedWindow::scripts_asked` in `crates/viewer-gtk/src/confined/scripts.rs`, `crate::host::beep` in
`crates/viewer-gtk/src/host/questions.rs`. Tests:
`a_script_s_beep_and_console_cross_as_the_in_process_viewer_raises_them` in
`crates/viewer-confined/tests/scripts.rs`; `a_script_s_beep_through_the_worker_is_said_as_in_process`
and `a_script_s_console_request_through_the_worker_is_said_as_in_process` in
`crates/viewer-gtk/src/confined/tests/asking.rs`. Context: ADRs 1702 and 1771 (the in-process beep
and console), ADR 5397 (the relay), ADR 5398 (the questions).

## The reading

Nothing had to cross that did not already. A run's `app.beep` and `console.show`, `hide` and `clear`
are `ScriptEdit::Beep` and `ScriptEdit::Console` in the outcome `pdf_script::wire` encodes, and that
outcome is what the window's runner answers the relay with (ADR 5397); the worker's view state applies
it, and the worker's viewer raises `Event::Beep` and `Event::Console` after the command, as in process
(`Viewer::ask_for_sounds`). Both events were already on the confined wire. What was missing was this
window serving them: it named both as unserved.

## Decision

- **The beep is the in-process window's function, made free.** `Host::beep` sounded GDK's display
  bell and said `viewer_host::script_timers::played`, or `unplayed` with no display; that body is now
  `crate::host::beep(document, sound) -> String`, and both windows call it, as `question_window` and
  `script_window` were made free for ADRs 5102 and 5398.
- **The console is `viewer_host::script_timers::console`'s line**, said: each window's console is its
  log (ADR 1771), and the confined window's log is the same `say`.
- A line a script logs is the run's report, which the confined window already prints as
  `Event::Reported`.

## Consequences

Through the worker, a beep and two console requests are the in-process viewer's events in the same
order; in the GTK window, the last sentence after each is the in-process window's. Each test failed
under a plant (the window's runner stripping both edits from a run's result; the GTK arms guarded off)
and passed once reversed (record 2655). `Event::Console` and `Event::Beep` leave the confined
window's unserved list.
