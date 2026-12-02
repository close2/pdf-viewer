# 2452 — Every window reads the next page ahead, and the gate judges the turn onto it

2026-12-02, worktree `pdf-viewer-lane5`. The owner's A1203, the half record 2448 left: the read
ahead in every host, two-page spreads, and bands for the two turns. ADRs 4243 (the toolkit windows
and the C ABI), 4244 (the confined worker's two frames), 4245 (spreads) and 4246 (the bands).

- **A flake first.** `batch.rs`'s `the_wrappers_last_line_names_the_seconds_gates_reads` accepted
  only "1" or "2" seconds for a one-second sleep and printed 3 under load; it now holds whole
  seconds, at least one, with no upper bound a loaded machine can cross.
- **Toolkit windows.** A provided `NativeWindow::read_ahead_at_rest`, called by GTK's `pump` and
  Qt's `drain` after their refresh and by the C ABI's `quorra_window_idle`; the drawing look takes
  the read in. Failing first: `viewer-ffi`'s idle test, red with `Window::idle` emptied.
- **Confined worker.** `FRAME_READ_AHEAD` (7) and `FRAME_CANCEL_READ_AHEAD` (8), greeting
  `PDFVCF19`; `quorra-confined` tells the worker once per command when its loop rests.
- **Spreads.** `Kept` holds a spread each side inside the same memo charge; two core tests failed
  on the one-page `Kept` (one read, 5953 operators on the turn back).
- **Bands** (ADR 4246 has the readings): six runs of the launch gate, each its own clock hold,
  ADR 1969's rule over the kept readings: `turn_ahead_ms` BPC 6.93 .. 14.4, WTPDF 8.69 .. 17.8,
  EC3 7.19 .. 13.0; `turn_back_ms` 3.98 .. 7.79, 3.25 .. 5.18, 5.88 .. 10.6. `turn_ms` sat inside
  its band in all six (BPC 10.0 to 11.1 ms, WTPDF 11.4 to 13.6, EC3 13.0 to 13.2), so no A/B was
  owed. One run failed on two cold first pages while this round's rustdoc build loaded the
  machine; the readings the gate declined in it are not in the bands.

Ledger: no row moves; nothing a page draws changes.

**Found on the way.** A thread the confined worker names dies with it: `Builder::name` is a
`prctl` the seccomp filter forbids, and the worker was killed by `SIGSYS` on its second frame.

**Gates.** Over `-p viewer-core -p viewer-host -p viewer-gtk -p viewer-qt -p viewer-ffi -p
viewer-ui -p viewer-confined`: fmt 0, clippy `-D warnings --all-targets` 0 (with `conformance`);
workers' `--bins` 0; nextest `--lib --bins --tests` with `viewer-device`, `viewer-accessibility`
and `pdf-transform` 3579 of 3580, the one the header count `header_and_library_agree` states, then
2 of 2 once it said 408; rustdoc of the seven 0; fuzz `check --bins` 0; `cargo test -p conformance`
0 once `doc/ui-boundary.md` named `PDFVCF19`; the counted launch 0, none of its figures outside;
the turn walk 0, 36 of 36 figures judged and none outside.

Left, in order: bands for the two figures on the two other machines' files, which state `none`;
`tools/bands.sh` taking a machine's row keys from its own directory rather than the first, which
states `none` for both; the Windows host's build, which this machine cannot run.
