# 2583 — quorra-print places pages on sheets, collates, and picks paper and tray

2026-12-07, worktree `pdf-viewer-lane6` on main at `80cace3f7`. RFC 0017 sections 4.2 and 6;
§12.2 Table 147; the Print Schema's keyword pages.

- **Premise held**: `options.rs`'s `LATER` named nine options; `viewer_host::printing` held
  `Scaling`, `PagesPerSheet` and the cell arithmetic, but in a crate `print-windows` does not depend
  on. **Premise that did not**: the writer and its reader admitted one page per `FixedPage` and only
  the bare flip as a root transform, so placement was a writer and reader change, not options alone.
- **Built (ADRs 4869, 4870)**: the arrangement moved to `print_job::sheet`, re-exported by
  `viewer_host::printing` (no copy); `xps::write_sheets` writes a sheet as one `FixedPage` with each
  page a root canvas `a,0,0,-a,left,top`, one shared dictionary and section 18.2's limits divided;
  the reader reads each root canvas as a page in its own space (`ReadPage::sheet`); `--scale`,
  `--n-up`, `--collate` (`JobCollateAllDocuments`), `--tray` (`JobInputBin`'s five), `--paper=auto`
  (each sheet's own `PageMediaSize`, named or `CustomMediaSize` in microns). Table 147: a silent job
  honours `/PrintScaling` ("nevertheless shall be honoured"), held under `/Enforce` only at the
  reader's level; `/PickTrayByPDFSize true` is its default where no paper or tray is named.
- **Tests read the job's own numbers**: `FixedPage` size, each root `RenderTransform`, `ContentBox`,
  and the tickets' keywords, unzipped from the package, worked by hand from ISO 216 and ECMA-388's
  1/96 inch (`package_parts.rs`, `print-windows/tests/placement.rs`). The placement and the
  collation planted out: four tests failed; restored, all pass.
- **CI**: the print loop runs `--paper=auto --collate` through `printed_check`, and the two-sizes
  fixture `--n-up 2 --scale fit --collate` on Letter, checking the status and the printed file.
- **Left in `LATER`**: `--raster`, `--route`, `--uri`, `--pdl` (transports not built). Left beside
  them: `--tray NAME` for a printer's own bins (needs `PrintCapabilities`); `FixedPrint` in the cell;
  fallback resolution by page scale; the C ABI's setters; a pixel check of a two-up sheet.

**Gates.** fmt 0 and clippy `-D warnings --all-targets` 0 over print-job, print-windows,
viewer-host and its six reverse dependents (third run; `too_many_lines` twice, an unused fixture);
`tools/platform-check.sh --lint x86_64-pc-windows-gnu` 0; pdf-sandbox, pdf-media-worker and
pdf-transform bins 0; nextest `--lib --bins --tests -j 8` under `xvfb-run -a` over print-job,
print-windows and viewer-host 0, 747 passed, the manifest expecting none; rustdoc 0; `fuzz` 0;
`cargo test -p conformance` 101 on a stale doc path and this record's draft, then 0.
