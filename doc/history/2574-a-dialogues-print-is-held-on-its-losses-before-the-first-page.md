# 2574 — A dialogue's print is held on its losses before the first page

2026-12-07, worked in the worktree `pdf-viewer-lane6`, on branch `round-2574` at `c99cadd6f`.
The owner on printing ("omitted text of input fields ... should never happen"); ADR 4337 point 5;
record 2573's first item left.

- ADR 4797: one decision for every dialogue route. `viewer_host::printing::hold` counts
  `PrintPage::losses` on the job's pages and hands them to `print_job::job::decide` in
  `Mode::Dialog`, which is the call the windowless printer makes. `viewer-host` now depends on
  `print-job`. The level is the reader's: `--print-losses=refuse|ask|warn|print` (`PrintLosses`,
  default `ask`), carried in `Settings` and `Policy::PrintLosses` onto `WindowState::print_losses`.
- GTK counts in `begin-print` over the dialogue's ranges, or over every page for "current" and
  "selection". It asks in the host's own question window inside a loop of its own. A refused or
  declined job is cancelled before `draw-page`, and its last word names the marks.
- Qt counts after `QPrintDialog` is accepted, before `QPainter::begin`. The question is a modal
  `QDialog` whose default is "Do not". New bridge calls: `print_hold` and `print_answered`.
- C ABI: `quorra_print_hold` (the pages, a `QUORRA_LEVEL_*`, a `QUORRA_PRINT_HOLD_*` verdict) and
  `quorra_print_held` (`QUORRA_PRINT_HELD_*` parts). Both are in the header, the C# interop and
  the entry-point counts. The C program gained a `--losses` mode that runs every level, and the
  plain page is its control.
- Tests: `viewer-host` `printing::losses` (five), GTK `print_losses_tests` (three), Qt
  `tests::print_losses` (three), and the C program's `--losses` run, all on a `Stamp` with no
  `/AP`. None could fail first: no route had a hold to call, so each test is new with its code.
- Record 2573's second item, in `viewer-core` `print_field_values`: a FreeText the reader adds
  prints its text; a field filled, saved and reopened prints its value; a `ReadOnly` field and a
  `Locked` widget print theirs; a signature widget prints its appearance, and an empty one owes
  nothing. All printed right, so there is no finding. The viewer has no edit that adds an Ink
  annotation, so no test covers one.
- Left: a restrictions-menu row for the level; moving the count off the window's thread if a
  measurement asks for it; the C ABI's window route (`quorra_window_*`), which prints the screen's
  pages and is not held.

**Gates.** These ran over print-job, pdf-model, viewer-core, viewer-host, viewer-gtk, viewer-qt,
viewer-ffi, viewer-confined, viewer-device, viewer-ui and print-windows. fmt 0; clippy `-D warnings
--all-targets` 0; workers built 0. nextest `--lib --bins --tests -j 8` under `xvfb-run`: 5549 run,
5548 passed, 1 failed. The failure was `header_and_library_agree`'s second entry-point count, which
was then raised to 447: 5 of 5 pass. The difference from `expected-failures-current.json` (empty)
is none. The gnu lint 0; rustdoc `-D warnings` private of viewer-host, viewer-gtk, viewer-qt and
viewer-ffi 0; conformance 0 once this paragraph was written (1 before: `records`). Fuzz `cargo check
--bins` 0.
