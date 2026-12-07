# 2593 — A printer's own tray by its label, and a two-up sheet checked cell by cell

2026-12-07, worktree `pdf-viewer-lane6` on the unmerged stack of rounds 2587, 2590 and 2591.
RFC 0017 section 4.2; ADRs 4869, 4870, 4902; ISO 32000-2 §12.2 Table 147.

- **`--tray NAME` (ADR 4949)**: `print_job::capabilities` reads a Print Schema `PrintCapabilities`
  — every named option of `JobInputBin`, `DocumentInputBin` and `PageInputBin`, names resolved by
  namespace scope, with its `psk:DisplayName` — and `print_windows::input_bins` asks the queue's
  print ticket provider for it (`PTGetPrintCapabilities`). A word that is not one of the five is a
  tray of the queue's own, matched by label, local name or name as written; the ticket states it
  under the feature that offers it, its namespace bound on the root. A name the queue does not offer
  is status 2 naming every bin it does; unreadable capabilities are status 7; one of the five sent to
  a queue is checked too; `auto` is never looked up; `--choose` refuses a queue's own tray. The dry
  run reads the queue `--printer` names and states label, option and feature.
- **Two-up on Windows (ADR 4950)**: `print_job::check::sheet` lays the oracle's pages at their cells
  and compares each cell's rectangle of the printed sheet; `printed_sheet` draws each page as the
  job does (ADR 4902) and CI runs it on the two-up print. Similarity alone did not discriminate: the
  first page drawn whole against its half-size cell read 0.913 while keeping none of 10 000 inked
  pixels, so a cell also keeps ADR 4840's `INK_KEPT` (constants moved into the library).
  Failing first: the misplaced, rescaled and swapped cells fail; with every cell read through the
  first cell's rectangle, the shifted case passed and the test failed.
- **Which bins "Microsoft Print To PDF" offers** is printed by CI's refusal step on
  `ci/round-2593-1`; this round could not read it.
- **Ledger**: 12.2 stays `departed`; no clause names a tray.
- **Left**: the C ABI's `quorra_print_job_set_tray` takes the five words only; `--tray` under
  `--choose` (keywords included) does not reach the dialog's `DEVMODE`; `--raster`, `--route`,
  `--uri`, `--pdl`.
- **Trap**: `tools/platform-check.sh x86_64-pc-windows-msvc` stops at `ring`'s C build script on
  Linux; the touched crates' `cargo check --target x86_64-pc-windows-msvc --all-targets` is the
  check that runs here.

**Gates.** fmt 0 and clippy `-D warnings --all-targets` 0 over print-job, print-windows, viewer-host,
viewer-ffi, viewer-core, viewer-confined, viewer-gtk, viewer-qt and viewer-ui;
`tools/platform-check.sh --lint x86_64-pc-windows-gnu` 0 (third run: `too_many_lines`,
`match_same_arms`, then `arithmetic_side_effects`); msvc check of print-job and print-windows 0;
pdf-sandbox, pdf-media-worker and pdf-transform bins 0; nextest `--lib --bins --tests -j 8` under
`xvfb-run -a` over the nine 2167 of 2168, `unsafe_position`'s count (37 and 8 now) the one, then
print-job and print-windows 192 of 192, the manifest expecting none; rustdoc 0; `fuzz` 0;
`cargo test -p conformance` 0 at the second run (this record's gates).
