# 2649 — A confined document's scripts run in the window's runner

2026-12-09, `pdf-viewer-lane5`, branch `round-2649` on `round-2647` (unmerged while this round worked;
main did not move). `runnable.rs` is not on main, so the write-then-run site in `viewer-confined`'s tests
is unchanged.

- **The relay (ADR 5397)**, in ADR 5382's order, one `MAGIC` move (`PDFVCF23`): the level crosses as
  `SCRIPTS_ASK` and `SCRIPTS_RUN`; `FRAME_SCRIPT` carries a relay's number and a call (a run, `waiting`,
  `take_resumed`, and the desk's three) and `FRAME_SCRIPT_ANSWER` the window's answer, which
  `Confined::receive` gives on the courier's thread. A run crosses in `pdf_script::wire`'s request and
  outcome bytes; the window rebuilds the event with `Request::event`, `Request::of`'s new inverse.
- **The tests** (`tests/scripts.rs`), each red under a plant and green once it was reversed:
  a calculation through the worker equals the in-process form (plant: the request carries no fields,
  so the realm never hears `A`); an endless calculation is killed at `DEADLINE` with the in-process
  sentence (plant: the window refuses every run); `MAX_DEATHS` losses stop the document's scripts
  (plant: a fresh runner per run, so no loss is counted); `off` makes no call (plant: `SCRIPTS_OFF`
  decoded as a level that runs). The protocol's own tests round-trip every call and answer.
- **The GTK window (ADR 5398)**: its opening's level crossed as uncarried, so `--confined --scripts on`
  refused the whole opening batch. It now runs, and *ask*'s question and a script's `app.alert` and
  `app.response` are put in the in-process dialogues; `script_window` is the shared one.
- **Not reached**: the archival conversion through the worker. `doc/todo/15` now lists it first, then
  the fresh copy, a script's console and beep, and the relay's unmeasured per-command cost.
- **Ledger**: no row moves; no clause's code changed.

**Gates.** Over `-p viewer-confined -p viewer-gtk`: fmt 0, clippy `-D warnings --all-targets` 0 (after
boxing a run's request, renaming `Answered::Taken` and moving the script arms out of `event`), bins 0,
nextest `--lib --bins --tests -j 8` under `xvfb-run -a` 0 (285 passed, 2 skipped; no difference against
`expected-failures-current.json`), `cargo test -p viewer-gtk --lib` under `xvfb-run -a` 0 (114 passed).
Over `-p pdf-script -p pdf-script-worker --features engine`: clippy 0, nextest 0 (275 passed, 4 skipped).
Rustdoc `-D warnings --document-private-items` 0; `cd fuzz && cargo check --bins` 0; conformance 101 on
`greetings` (`doc/ui-boundary.md` named `PDFVCF22`) and on this paragraph, then 0.

**Habit.** The harness moves a Bash call past 120 s to the background whatever `--wall` says; give a
`tools/wait.sh` call `timeout: 600000` explicitly, or each wait is a second turn.
