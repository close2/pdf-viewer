# 2455 — The confined boundary, measured against the in-process window

2026-12-02, worktree `pdf-viewer-lane5`. The owner's A1128, its measuring half: what the confined
host costs over the in-process window on the device, before the default switch. ADRs 4255 (the bands
retake's template) and 4256 (the A/B and its verdict).

- **Round 2452's leftover first.** `tools/bands.sh write` rendered from `ls -d machines/*/ | head -1`,
  the software adapter's directory, whose `none` for `turn_ahead_ms`/`turn_back_ms` would have
  replaced the RX 580's bands on a retake. `tools/bands.sh template <fingerprint>` now names the
  machine's own directory, or for a new machine the one stating the fewest `none`. Failing first:
  `tools/conformance/tests/bands.rs`, both tests red on the missing subcommand.
- **The crossing.** Already a descriptor (ADR 0812): `SCM_RIGHTS` beside `Command::Open`, read by
  `pread64`. No `mmap`, so no new system call: 22.5 MB of `PDF32000_2008.pdf` adds 5.4 ms to the
  open where 5.6 kB of `opt_demo.pdf` adds 9.9.
- **The instrument.** `crates/viewer-ui/examples/confined_against_in_process.rs`: the launch gate's
  sequence in both shapes, a fresh process per reading on a dropped cache, the arms alternated, the
  device up before the clock under the code's own lock. Its first sitting sent no zero viewport
  before the confined open, so the worker read page one inside it, and its in-process arm held two
  viewers at once; both fixed before the sitting the ADR keeps.
- **The verdict.** `turn_ahead_ms` in its band on all three rows; `turn_ms` in on BPC and out by
  0.5 and 1.0 ms on WTPDF and EC3; `cold_open_ms` out on every row (+9 to +10 ms fixed, +40 on
  `bug1815476.pdf`); `turn_back_ms` out by two to three times (+8 to +19 ms). The turn back is the
  first cut: the host decodes a fresh list per frame, so the device's caches, keyed by `Arc`, miss a
  page the worker kept. The second is the worker's start on the open's clock.
- **The clock hold** waited 75 minutes behind the train's single-threaded walk; the sitting ADR 4256
  keeps ran outside it at a load of 4.8, two earlier sittings agreeing.

Ledger: no row moves; nothing a page draws changes.

**Gates.** Over `-p viewer-ui -p conformance`: fmt 0; clippy `-D warnings --all-targets` 0; workers'
`--bins` 0; nextest `--lib --bins --tests` 658 of 658; rustdoc 0; `cargo test -p conformance` 0.
The counted launch 0: 37 figures banded, 0 outside; the turn walk 0: 36 of 36 judged, 0 outside.

Left, in order: the host keeping the decoded list of a kept page (or interning across frames), then
the worker started beside bring-up, then `bug1815476.pdf`'s 40 ms open in the worker; then the
default switch (A1128 option 2).
