# 4586 — `quorra_print_*` is a C ABI of steps over the print job

Session 2544. Status: **accepted**. RFC 0017 section 4.1's C ABI, in ADR 0247's shape, over ADR
4585's library.

## Decision

1. **Twenty-nine entry points in `viewer-ffi`** (`src/abi/print_job.rs`, the crate's one `unsafe`
   module; the numbers and the batch are safe Rust in `src/printing.rs`): `quorra_print_job_open`
   and `_free`; eleven setters (`_set_printer`, `_copies`, `_duplex`, `_pages`, `_paper`, `_dpi`,
   `_restrictions`, `_wait`, `_jpeg_passthrough`, `_package_only`, `_interactive`); the steps
   `_choose_printer`, `_prepare`, `_answer`, `_deliver` and `_run`; `_progress`; the reads
   `_report`, `_question`, `_question_detail` and `_package`; and the batch `quorra_print_losses`,
   `_count`, `_kind`, `_page`, `_sentence`, `_free`. Declared in `include/quorra.h` and in
   `hosts/windows/Quorra.Interop/Native.Printing.cs`, both held to the library by the existing
   agreement tests.
2. **Each step answers twice**: its `int32_t` is a `quorra_status` about the pointers, as every
   entry point's is, and what the job did is written through `int32_t *exit_status` — the number
   `quorra-print` would exit with (`QUORRA_PRINT_*`, read from `Status::code` by the header test).
   RFC 0017 had `quorra_print_job_run` *return* the exit status; that would make 1
   (`QUORRA_NULL_ARGUMENT`) and 1 (warned) the same number.
3. **The document is bytes the caller owns**, not a path: `viewer-ffi` opens no path
   (`quorra_open`, `quorra_archive`), and a .NET host already holds the file. A document that does
   not open is a job stopped at `QUORRA_PRINT_UNOPENED`, read through the report.
4. **Settings are the CLI's words where the CLI has words**: `_set_pages` takes `"1-3,7"` and
   `_set_paper` a paper's name through the same parsers (`print_windows::job::page_ranges`,
   `paper_named`); `_set_duplex` takes `QUORRA_DUPLEX_*` and `_set_restrictions`
   `QUORRA_RESTRICT_*`, whose `INHERIT` is "no level stated". A value the job does not take is
   `QUORRA_OUT_OF_RANGE` and leaves the setting as it was. RFC 0017's `_route`, `_scaling`, `_tray`
   and `_max_spool` are phase 3's options (ADR 4527's status 9) and have no entry point until they
   are built: a function added later costs a compiled caller nothing (ADR 0247 point 1).
5. **The batch is restrictions and losses together**, restrictions first, each entry with a
   `QUORRA_PRINT_FINDING_*` kind (a loss, or a restriction warned, asked or refused), its page, and
   its sentence; a restriction's page is `QUORRA_WRONG_KIND`, not a sentinel. RFC 0017's one
   `quorra_print_losses_at` is three accessors, ADR 0247's "a new accessor per field". The batch's
   C type is `quorra_print_loss_batch`: C has one namespace for tags' typedefs and functions, and
   `quorra_print_losses` is the function.
6. **Progress is polled, between steps**: `_progress` answers `QUORRA_PRINT_STAGE_*`. A job is not
   `Sync`, so it is not read while another thread runs a step on it; a host that wants the work off
   its interface thread runs the steps there and polls between them.
7. **What reaches Linux**: the C program `c/print_a_job.c` (`tests/a_c_program_drives_the_abi.rs`)
   refuses a loss silently and reads it from the batch, answers an interactive job's question,
   takes its package and reads it back as XPS, runs a clean page under every setting, sees a queue
   job end at status 7 with the reason said, and a non-document at 3. **The Windows half** — the
   dialog, the spool to a real queue, the wait — is the same calls with `_set_package_only(false)`;
   it needs a step in CI's `print-windows` job that builds `viewer_ffi.dll` and runs the program
   against "Microsoft Print To PDF" (named for the orchestrator; `ci.yml` is another round's).

## Consequences

- `viewer-ffi` depends on `print-windows`, and links Microsoft's `windows` crate on Windows; the
  export count is 439.
