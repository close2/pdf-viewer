# 2647 — The confined tests wait on what the window keeps, and where its scripts will run

2026-12-09, `pdf-viewer-lane5`, branch `round-2647` on `round-2644` (unmerged while this round worked).
`runnable.rs` is not on main, so the write-then-run site in `viewer-confined`'s tests is unchanged.

- **The flaky test (ADR 5381)**: `panels::a_page_s_row_through_the_worker_is_the_in_process_row` waited
  on `heard.has_panels()`, which the next exchange replaces. Every wait on `Heard` in
  `confined::tests` was read against `Heard::ask`. Answers asked every exchange (selection, find,
  highlight, focus, fields, popups, screens) are a kept state; the pointer's are re-said by `hover`;
  the reading, page rows, previews and opening panel already waited on window state. The panels were
  the one left: three waits and two negative assertions in `tests/panels.rs`. `build_panels` now
  keeps, in test builds, the answers it built from as `Side::built`, and the tests read that.
- **Proof under load**, ADR 5293's instrument: eight busy loops on CPUs 28-31, the
  `pointer,filling,tabs,speaking,pressing` tests beside, `confined::tests::panels` in front, same CPUs,
  one `xvfb-run -a` display. Before: 6 of 10 runs failed, each at the two-minute guard with "never heard the
  panels' answers", round 2644's failure. After: 20 of 20 passed, 3.8 to 7.1 s each.
- **Scripts (ADR 5382, not built)**: the view worker can start no process (`execve`, `fork` and
  `vfork` are on no list), so `ScriptWorker` cannot be its runner. Decided: the runner
  `viewer_host::scripting` makes stays on this side, and the worker's viewer is handed a relaying
  runner whose run is an exchange inside the command (`exchange_with_the_host`), answered by
  `Confined` where it reads a reply. The relay is three wire additions, the courier's answering and
  the tests together; it did not fit after the sweep, and `doc/todo/15`'s row 1 now names its order.
  Rows 2 and 3 are the archival conversion and the fresh copy.
- **Ledger**: no row moves; no clause's code changed.

**Gates.** Over `-p viewer-gtk`: fmt 0 (after `cargo fmt` wrapped three closures), clippy
`-D warnings --all-targets` 0, bins 0, nextest `--lib --bins --tests -j 8` under `xvfb-run -a` 0
(127 passed, 1 skipped, no difference against `expected-failures-current.json`), `cargo test --lib`
under `xvfb-run -a` 0 (114 passed), rustdoc 0; conformance 101 on one test, this record's
unfilled gates paragraph, and `--test records` 0 once filled.

**Habit.** A test instrument that copies a test binary away from its build directory loses the worker
programs beside it; run the binary where cargo wrote it.
