# 2544 — The print job is a library, and C drives it

2026-12-05, worktree `pdf-viewer-lane6` on main at `dec66ebea`. RFC 0017 section 4.1; record 2542's
left item 1 and record 2538's left.

- **The job is `print_windows::job` (ADR 4585).** `src/bin/quorra-print/job.rs` moved whole into
  `src/job/steps.rs` behind `PrintJob`: `open`, one setter per setting, `choose_printer`,
  `prepare` (→ `Prepared::Ready` or `Asking`), `answer`, `deliver`, `run`. Losses, restrictions
  (with `Treatment`), the `Question`, `Status`, `Stage` and the package are returned typed; a
  stop is recorded and answered again by every later step. `set_interactive` lets a host with a
  window take the question. The binary is a shell (options, file read, `run`, `--dry-run`'s
  write); its tests and statuses are unchanged and pass unchanged. `job/` forbids `unsafe`, and
  `unsafe_position.rs` now holds that and that nothing else names a document reader.
- **`quorra_print_*` (ADR 4586)**: 29 entry points in `viewer-ffi` (`abi/print_job.rs`,
  `printing.rs`), declared in `quorra.h` and `Native.Printing.cs`; the exit status through an
  out-parameter, the document as bytes, losses and restrictions as an owned batch
  (`quorra_print_loss_batch`: the RFC's type name collided with its function in C's namespace,
  which `gcc` said), progress polled. `c/print_a_job.c` drives it on Linux: a silent refusal
  (5) with its loss read from the batch, an interactive question answered (1) and its package
  taken and read back as XPS, a run under every setting (0), a queue that is not there (7), a
  non-document (3).
- **`printed_check` takes the job's copies** (`[COPIES]`, default 1) and expects that many copies
  of the original's pages. Not `/NumCopies`: under ADR 4546 a silent job prints the queue's count,
  so CI's `vector-page` (`/NumCopies 2`, no `--copies`) should print one page. Record 2538's
  two-page print is then unexplained by this tree — no `num_copies` reaches `print-job` or the
  silent plan — and the next Windows run says which.
- **CI (round 2540 holds `ci.yml`)**: the `print-windows` job should build `viewer-ffi`'s DLL and
  run `c/print_a_job.c`'s Windows half against "Microsoft Print To PDF"
  (`_set_package_only(false)`), and add `'type3-text'` to the fixture loop (record 2542).
- **Ledger**: no row moves (RFC 0017's ABI is not a clause; ECMA-388 is not ledgered).
- **Left**: the Windows run of the C program; RFC 0017 phase 3's settings (`_route`, `_scaling`,
  `_tray`, `_max_spool`) when built.

**Gates.** fmt 0 (after one reformat of `printed_check`); clippy `-D warnings --all-targets`
(`print-job`, `print-windows`, `viewer-ffi`, `viewer-core`, `viewer-confined`) 0; `platform-check.sh
--lint x86_64-pc-windows-gnu` 0; clippy `print-windows` `x86_64-pc-windows-msvc` 0; `pdf-sandbox
--bins` 0; nextest `-j 8 --lib --bins --tests` of the set 1 125 passed, 6 failed, 3 skipped — the
six `viewer-ffi` window tests that start `pdf-media-worker` or `quorra-transform-worker`, unbuilt in
this directory; with both built, 7 of 7 pass; no manifest difference; rustdoc 0; `fuzz` 0;
`cargo test -p conformance` 0.
