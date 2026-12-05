# 2537 — `quorra-print` asks for the printer first when told to, and waits for its job

2026-12-05, worktree `pdf-viewer-lane3` on main at `751aae429`. RFC 0017 §6's phase 3 for the executable.

- **`--choose` (ADR 4541).** Document opened, queue read, then `PrintDlgExW` on its own
  single-threaded thread, owned by a never-shown `STATIC` window, refused where the window station
  is not visible. Seeded with the queue's `DEVMODE` plus options, else Table 147 (driver-validated),
  its `DEVNAMES`, and up to 64 ranges; `PD_USEDEVMODECOPIESANDCOLLATE`. Print: the dialog's printer,
  pages and `DEVMODE` win, each reported "(the dialog)"; the job's ticket is the whole `DEVMODE`
  through `PTConvertDevModeToPrintTicket` at job scope, so a driver-page choice is not dropped.
  Cancel or Apply exits 8. Losses are found on the pages the dialog chose, after it.
- **The question (ADR 4542).** At `ask` (or no level) one `TaskDialog`, every loss in it; yes
  exits 1, no 5. `build.rs` embeds the Common-Controls 6 manifest for MSVC links; a GNU build
  asks with `MessageBoxW`, since importing `TaskDialog` without the manifest stops the program starting.
- **`--wait[=SECONDS]` (ADR 4543).** A `IPrintDocumentPackageStatusEvent` sink names the job;
  `GetJobW` every 500 ms; printed 0, failed 7, still queued at the ceiling (600 s default) the new 10.
- **`--password-stdin` (ADR 4544).** First stdin line into a `Secret`, once, for every document;
  wrong and missing passwords are each a status-3 sentence. Tested end to end on an encrypted fixture.
- **Resolution (ADR 4545).** `--dpi`, else the `DEVMODE`'s positive `dmPrintQuality`/`dmYResolution`,
  else the finest `DC_ENUMRESOLUTIONS` pair, larger axis, held to 150–600; else 300.
- **`/NumCopies` (ADR 4546).** No ceiling (none derivable). A silent job prints the queue's count
  (or `--copies`) and says the request; under `--choose` it seeds the dialog §12.2 names.
- **Shape.** `src/abi.rs` became `src/abi/{mod,dialog,ask,status}.rs` under the one lift;
  `devmode`, `dialog`, `wait` are plain Rust, tested on Linux, with `cfg(windows)` tests pinning
  their numbers to Microsoft's bindings. `unsafe_position`: 34 `unsafe fn`, 7 blocks.
- **Only Windows runs it.** Nothing here has run on Windows. CI's `print-windows` job ends with
  `quorra-print --choose …` expecting 9: that step now opens a dialog and must change (round 2536
  holds `ci.yml`). The owner's machine confirms the dialog's choices reaching paper, the manifest,
  the status sink and `GetJob` on a real queue.
- **Left**: a Table 22 restriction at `ask` under `--choose` still refuses rather than joining the
  question; the rest of phase 3 (`--raster`, routes, `--max-spool`, the C ABI).
- **Ledger**: no row moves (§12.2's Table 147 rows are already `implemented`).

**Gates.** fmt 0; clippy `RUSTFLAGS=-D warnings --all-targets` (`print-windows`) 0; clippy
`--no-deps --all-targets -D warnings` for `x86_64-pc-windows-gnu` 0 and `-msvc` 0; `cargo check
--all-targets` for `x86_64-pc-windows-msvc` 0; `pdf-sandbox --bins` 0; nextest `-j 8 --lib --bins
--tests` (`print-job`, `print-windows`; no reverse dependent) 85 passed, no manifest difference;
`viewer-qt --test unsafe_position` 0; rustdoc `-D warnings --document-private-items` Linux 0 and
MSVC 0; `fuzz` not owed (no fuzz target reaches `print-windows`); `cargo test -p conformance` 0 (first run 1 failure, this round's: `state_sections` read the moved
`src/abi.rs` as still tracked; the deletion is staged).
