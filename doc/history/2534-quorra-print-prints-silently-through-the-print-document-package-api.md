# 2534 — `quorra-print` prints silently through the Print Document Package API

2026-12-05, worktree `pdf-viewer-lane6` on main at `89b5d29a9`. RFC 0017 §6's phase 2, its last slice.

- **The crate (ADR 4525).** `print-windows`, Microsoft's `windows` 0.62.2 (already locked for
  `wgpu-hal`; MIT OR Apache-2.0; eight `Win32_*` features), not `windows-sys`, which has no COM
  interfaces. `src/abi.rs`, Windows only: one `unsafe_op_in_unsafe_fn` lift, ten `unsafe fn`, four
  `unsafe` blocks under `SAFETY` comments; `tests/unsafe_position.rs` counts them (plant: an
  `unsafe` block in `settings.rs` fails it). Off Windows every call is `Error::NotWindows`. The sixth
  name on `viewer-qt`'s lift list.
- **Silent mode (ADR 4526).** Losses, then the package written, read back and every text field's
  characters looked for in its glyph runs, then `decide` once in `Mode::Silent`, all before any
  Windows call. `EnumPrinters` level 4 / `GetDefaultPrinter`; `DocumentProperties` and
  `GetPrinterDriver` level 8 for the report; `CreatePackageFromStream1`, the job target with the
  ticket stream, OpenXPS where offered, `AddPage` per page, `Close`. Settings: option, else Table
  147, else left to the queue (`settings::choose`); `print-job`'s ticket gains `PageMediaSize`.
- **`quorra-print` (ADR 4527).** Silent mode's options; the phase-3 options exit 9, "not built
  yet". The report says RFC 0017 §4.4's confinement on every run.
- **CI (ADR 4528).** Job `print-windows` on `windows-latest`: two fixtures (pdfium 932's shape, a
  vector page) printed to a "Microsoft Print To PDF" printer on a file port; `printed_check` reads
  each back. Calibration here: a blank page against the form reads structural similarity 0.993 and
  fails only by its three field values, so the text check is the one that sees pdfium 932.
- **Only CI has run**: every Windows call, the spool, the port, the printed PDFs' text and pixels.
  Here: `cargo check` for `x86_64-pc-windows-msvc` and clippy `--no-deps -D warnings` for
  `x86_64-pc-windows-gnu`, both 0.
- **Main, not this round**: clippy with `RUSTFLAGS=-D warnings` fails in `pdf-model`
  (`content.rs` `too_many_lines`, from `17ab8976c`), and `pdf-sandbox` warns of dead code on
  Windows targets; the gates below used `--no-deps`.
- **Install**: `quorra-print` joins `tools/batch.sh`'s `install_binaries`; off Windows it dry-runs.
- **Ledger**: no row moves (§12.2's Table 147 entries and §12.5.3 are already `implemented`).

**Gates.** fmt 0; clippy `--no-deps --all-targets -- -D warnings` 0 (`print-job`, `print-windows`,
`viewer-qt`), and for `x86_64-pc-windows-gnu` 0; `cargo check` for `x86_64-pc-windows-msvc` 0;
workspace `cargo check --all-targets` 0; workers 0; nextest `--lib --bins --tests` (`print-job`,
`print-windows`, `viewer-core`, `viewer-confined`) 983 passed, no manifest difference; `viewer-qt`
`unsafe_position` 0; rustdoc 0; `fuzz` 0; `cargo test -p conformance` 0 (first run 3 failures, all this round's: `quorra-print` not in `install_binaries`, `RFC 0017 §4.3` read as a clause, this paragraph unwritten).

**Left**: `--choose`, `--wait`, `--password-stdin` and the rest of phase 3; the printer's own
resolution for `--dpi`; whether a document's `/NumCopies` wants a ceiling in a silent job.
