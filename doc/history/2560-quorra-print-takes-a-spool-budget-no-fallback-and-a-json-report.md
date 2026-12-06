# 2560 — `quorra-print` takes a spool budget, `--no-fallback` and a JSON report

2026-12-06, worktree `pdf-viewer-lane3` on main at `b6329b66d`. RFC 0017 section 6's phase 3,
the options a Linux `--dry-run` can test with no new Windows call.

- **`--max-spool SIZE`** (ADR 4709): the package as written against a budget, 512 MB by default;
  past it the job stops before its losses are decided with the new status 6
  (`Status::SpoolTooLarge`, `QUORRA_PRINT_SPOOL_TOO_LARGE`), its bytes, the budget and the bytes in
  fallback regions said. A dry run is held to it and writes nothing. `SIZE` takes bytes, `kB`/`MB`/
  `GB` and `KiB`/`MiB`/`GiB` (`job::spool_size`). C setter `quorra_print_job_set_max_spool`
  (header, C#, the C program's `budgeted` case; export count 441).
- **`--no-fallback`** (ADR 4710): a package with any fallback region stops at status 5, each region
  named in a `refused: fallback:` line; `PrintJob::set_no_fallback`. No C setter (section 4.1 names
  none).
- **`--report json`** (ADR 4711): one object a document on one line, schema
  `quorra-print-report/1`, from `PrintJob::report_json` (new `job/report.rs`, `serde_json`); the
  job's record now keeps the printer, resolution, pages, page notes, fallbacks and package size
  typed.
- **Fixture**: `multiplied_page` (a `Multiply` blend, section 3.5's blend-mode row), in
  `print_fixtures` too; not added to CI's Windows print loop.
- **Left in `LATER`**: `--scale` and `--n-up` (placing pages on a sheet is the XPS writer's, which
  round 2559 holds this batch), `--route`, `--uri`, `--pdl`, `--tray`, `--collate`, `--paper=auto`
  and `--raster`.
- **Ledger**: no row moves (RFC 0017's options are not clauses; ECMA-388 is not ledgered).

**Gates.** fmt, clippy `-D warnings --all-targets` of `print-windows` and `viewer-ffi`,
`print-windows`' msvc clippy and `platform-check.sh --lint x86_64-pc-windows-gnu` exit 0. The first
nextest of the pair failed the `viewer-ffi` export and signature counts (440 to 441, 421 to 422),
then updated; the final nextest `-j 8 --lib --bins --tests` 166 of 166, rustdoc `-D warnings
--document-private-items` 0 and conformance 0. Fuzz does not depend on either crate, so its check
was not run.

**Left**, in order: `--scale`/`--n-up` once the XPS writer is free; a C setter for `--no-fallback`
and a `_report_json` read if a host asks; the multiplied fixture in CI's Windows loop; section
3.8's predicted spools (XGC on v3, `--raster` without PNG) in phase 3's Windows half.
