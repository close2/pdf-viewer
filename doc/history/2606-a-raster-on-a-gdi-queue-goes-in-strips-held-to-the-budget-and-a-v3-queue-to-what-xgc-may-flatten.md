# 2606 — A raster on a GDI queue goes in strips held to the budget, and a v3 queue to what XGC may flatten

2026-12-08, worktree `pdf-viewer-lane6` on the unmerged stack of rounds 2597 to 2604.
RFC 0017 sections 2.3, 3.1, 3.3, 3.5, 3.8, 4.2 and 6; A1762 items 1 and 2; ADRs 4527, 4543, 4999.

- **Phase 3, before**: `--choose`, `--wait` (ADR 4543), the C ABI with tray, raster and no-fallback
  were built; `--route` was status 9 whole; nothing held a v3 queue to the budget.
- **`--route` (ADR 5053)**: `auto|xps|gdi` read; `gdi` without `--raster` is status 2
  (`GDI_IS_A_RASTER`); `--route=ipp`, `--route=raw`, `--uri`, `--pdl` stay 9. The text and JSON
  reports name the route.
- **The GDI transport (ADR 5054)**: `print_job::gdi` draws each sheet in ADR 4999's bands, cuts
  64-row strips, leaves white strips out, sends grey strips at 8 bits over a palette and others at
  24, or every strip as `BI_PNG` where the driver answers `CHECKPNGFORMAT` (asked with a one-pixel
  sample at prepare, every strip again before `StartDoc`). The spool is counted as [MS-EMF]
  2.3.1.7's `EMR_STRETCHDIBITS` records and the writer stops at the first strip past
  `--max-spool` (status 6), so nothing is sent and memory stays within the budget. The band
  stream is the one artefact: `--dry-run`'s file, `gdi::read`'s input, the `abi`'s strips.
  `abi::gdi`: `CreateDCW` under the driver's conversion of the job's ticket, `ResetDCW` for a
  sheet's own paper, `strip_destination` from `LOGPIXELS`/`PHYSICALOFFSET`, `AbortDoc` on a failed
  page; `--wait` follows `StartDoc`'s job number by `GetJob`. Eight `unsafe fn`s, two blocks.
- **XGC (ADR 5055)**: on a queue whose driver lacks `PRINTER_DRIVER_XPS`, `print_job::xgc`
  predicts from the package read back, by section 3.5's v3 column: images at their samples,
  opacity, masks and gradients at their device area, 24 bits padded. Said on every v3 job; past the
  budget, status 6 naming the costliest construct and `--raster --route gdi`'s counted size.
- **CI**: `vector-page` and `soft-masks` through `--raster --route gdi` to "Microsoft Print To PDF",
  read back by the new `printed_check --raster` (images expected, text not read); the report prints
  the runner's `CHECKPNGFORMAT` answer and driver kind. The orchestrator pushes `ci/round-2606-1`.
- **Plants**: strips written top-down and alpha one level off, planted together, fail five of eight
  `gdi_bands` tests.
- **Ledger**: no row; no clause of ISO 32000-2 names a transport.
- **Left**: the C ABI's `_route`; XGC measured on a real v3 queue (owner's machine).

**Gates.** fmt 0 and clippy `-D warnings --all-targets` 0 over print-job, print-windows, viewer-ffi
and viewer-host; `tools/platform-check.sh --lint x86_64-pc-windows-gnu` 0 (first run: an XPS
match missing the GDI arm, now `Transport`); msvc clippy of print-job and print-windows 0;
pdf-sandbox, pdf-media-worker and pdf-transform bins 0; nextest `--lib --bins --tests -j 8` under
`xvfb-run -a` over the four 954 of 954, the manifest expecting none; rustdoc 0 at the third run
(ambiguous `write`, `read` links); `fuzz` 0; `cargo test -p conformance` 0 at the second run (the
first read this paragraph's placeholder).
