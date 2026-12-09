# 2655 — The confined window serves a script's beep and a restriction's ask

2026-12-09, `pdf-viewer-lane5`, branch `round-2655` on `d665de280`. `runnable.rs` is not on main, so the
write-then-run site in `viewer-confined`'s tests is unchanged.

- **A script's beep and console (ADR 5445).** Nothing new crossed: the outcome the window's runner answers
  with already carried `ScriptEdit::Beep` and `::Console`, and the worker's viewer already raised the
  events. The GTK window now sounds and says them by the in-process functions (`crate::host::beep`, made
  free). Tests: the worker's events equal the in-process viewer's (plant: the window's runner strips both
  edits); GTK says the in-process lines (plant: both arms guarded off).
- **A restriction's *ask* (ADR 5446).** `Event::Asking` is put in `question_window` in
  `viewer_host::asked`'s words; the answer crosses as `Command::Answer`, a `no` said by `declined`. The
  witness is §12.11.6's `/Requirements` over §12.11.3's threshold. Tests: through the worker the question
  and opening equal in-process for `yes` and `no` (plant: `Answer`'s `proceed` encoded inverted); GTK puts
  it, `yes` shows the page, `no` is said (plant: the arm guarded off).
- **The relay's cost after a first run (ADR 5447).** Each script answer ends with whether the window's
  runner holds nothing (`ScriptWorker::holds_nothing`, through `ScriptAsks::holds_nothing`, default
  `false`), and the relay stops polling until its next run; `PDFVCF24`. `relay_cost` gained the arm:
  6, 6 and 12 calls a round fell to 0, a turn from 0.50 ms to 0.08, as at `off`. Tests: no call after a
  finished run (plant: the window never says so); a script's question keeps the polls asked until it has
  resumed (plant: the window always says so). The question test first failed on its fixture, not the
  code: the resumed value recalculated `Total`, whose script asked again.
- **Left**: a batch still goes one command at a time (0.14 to 0.31 ms for four scrolls, `off` 0.06);
  pipelining is `confined_transport::link`'s, shared by every worker. `doc/todo/15` lists it alone.
- **Ledger**: no row moves; no clause's code changed.
- `relay.rs`'s `mem::forget` of a received descriptor failed the Windows lint (`forget_non_drop`) since
  record 2649; it now carries a Windows-only `expect`.

**Gates.** Over `-p viewer-confined -p viewer-gtk -p viewer-core -p viewer-host -p pdf-script-worker`:
fmt 0 and clippy `-D warnings --all-targets` 0 (after splitting the report out of the GTK `event` match,
past `too_many_lines`), `platform-check.sh --lint x86_64-pc-windows-gnu` 0, bins 0, nextest `--lib --bins
--tests -j 8` under `xvfb-run -a` 0 (1703 passed, 7 skipped; no difference against
`expected-failures-current.json`), `cargo test -p viewer-gtk --lib` under `xvfb-run -a` 0 (122 passed);
`pdf-script-worker --features engine` clippy 0, nextest 0 (61 passed, 1 skipped). Rustdoc `-D warnings
--document-private-items` 0 for each; `cd fuzz && cargo check --bins` 0; conformance 0.

**Habit.** A plant script that runs `cargo test` over two test binaries needs `--no-fail-fast`: the
first binary's failure stops the second, and its plants are never read.
