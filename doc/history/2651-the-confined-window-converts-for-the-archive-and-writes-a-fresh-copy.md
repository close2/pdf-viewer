# 2651 — The confined window converts for the archive and writes a fresh copy

2026-12-09, `pdf-viewer-lane5`, branch `round-2651` on `round-2649` (unmerged while this round worked;
main moved to `b56b75087` without it). `runnable.rs` is not on main, so the write-then-run site in
`viewer-confined`'s tests is unchanged.

- **The archival conversion (ADR 5413)**, `doc/todo/15`'s first item: Shift+A, Control+Shift+A and
  Shift+Escape are the in-process rows; the chooser is the in-process dialogue, now
  `crate::host::archive_choice`; the worker's grant starts `viewer_host::archiving::Converter` in
  `quorra-transform-worker` over this side's copy of the file, and `write_beside` writes it. One
  conversion per tab, as one worker per tab; a missing transform worker is refused, not asked about.
- **The copy encrypted afresh (ADR 5414)**, the second item: the worker's offer in the in-process
  chooser, now `crate::host::fresh_copy_chooser`; `Command::SaveFreshCopy` to the worker; the copy written
  by `viewer_host::saving::fresh_copy`. The file keyed on no `/ID` is now shared test support.
- **A defect (ADR 5415)**: the confined GTK window wrote a worker's update with the in-process writer,
  unchecked; it now uses `saved_update`, as `quorra-confined` does.
- **The relay's cost (ADR 5416)**, measured by `examples/relay_cost.rs` (release, 400 rounds, three
  runs; numbers in the ADR): at `on` a turn cost three to five times `off`, six calls a turn. A relay
  that has asked for no run now answers its polls itself, exactly as the window would: a turn at `on`
  is now `off`'s. After a first run the polls return, and batches still go one at a time; both named.
- **The tests**, each red under a plant and green once it was reversed: the chooser's choice converts
  and is written beside (plant: the grant starts nothing); `--archive` converts and Shift+Escape stops
  it with nothing written (plant: the stop finds nothing); the refused save's chooser writes the copy
  (plant: its answer sends nothing); a forged update is not written (plant: the old writer); a document
  whose scripts have not run is polled without a call (plant: every poll asked).
- **Ledger**: no row moves; no clause's code changed.

**Gates.** Over `-p viewer-confined -p viewer-gtk -p viewer-core`: fmt 0; clippy `-D warnings
--all-targets` 101 (two `semicolon_if_nothing_returned`), then 0; bins 0; nextest `--lib --bins --tests
-j 8` of `viewer-confined` and `viewer-gtk` under `xvfb-run -a` 0 (290 passed, 2 skipped; no difference
against `expected-failures-current.json`); `viewer-core`'s `fresh_copy` 0 (2 passed); `cargo test -p
viewer-gtk --lib` under `xvfb-run -a` 0 (118 passed); rustdoc `-D warnings --document-private-items` 0;
fuzz not owed (no public type changed); conformance 101 on `bounded` (the example's build line) and on
this paragraph, then 0.

**Habit.** `cargo build` takes `--bins` once for all `-p`s; a second `--bins` is an argument error that
a `| tail` hides, and the gate then tests the old workers (trap 10's failure, silently).
