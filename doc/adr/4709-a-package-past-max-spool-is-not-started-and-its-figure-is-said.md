# 4709 — A package past `--max-spool` is not started, and its figure is said

Session 2560. Status: **accepted**. RFC 0017 section 3.8's budget and section 4.2's status 6, for
the native XPS route — the one route built.

## Decision

1. **The budget is counted on the package as written**: `PrintJob::set_max_spool`, `quorra-print
   --max-spool SIZE` and `quorra_print_job_set_max_spool` set it, and where none is set it is
   `DEFAULT_MAX_SPOOL`, section 3.8's 512 MB (A1762 item 1). The check runs in the `package` step,
   after check 3's read-back and before the job's one decision on losses, so a job past it puts no
   question and reaches no queue: RFC 0017's "is not started".
2. **The stop is `Status::SpoolTooLarge`, code 6** (`QUORRA_PRINT_SPOOL_TOO_LARGE`), with the
   package's bytes, the budget, and the bytes its fallback regions carry said in a `refused:` line.
   The alternative said is the one this route has: a larger `--max-spool` sends it, and where
   fallback regions carry part of it a lower `--dpi` draws them smaller. Section 3.8's other
   alternative, `--raster`'s size, is named only once `--raster` exists.
3. **A dry run is held to it as well**: `--dry-run` writes the queue's bytes, and is the queue's job
   rehearsed on any system; a package over the budget is not written. The C ABI's
   `_set_package_only` follows the same rule.
4. **`SIZE` is a whole number of bytes, or one with `kB`, `MB`, `GB` (powers of 1000, the units
   section 3.8's "512 MB" is written in) or `KiB`, `MiB`, `GiB`**, in any case
   (`print_windows::job::spool_size`). Zero, a fraction, a sign and a size past `u64` are usage
   errors (status 2); 0 in the C setter gives the default back, as every other setter's 0 does.

## Consequences

- What section 3.8 says the budget guards — XGC's flattening on a v3 queue and the raster route
  without PNG — is phase 3's Windows half and `--raster`'s, and each is a *predicted* spool this
  check does not yet make. On a v4 or XPSDrv queue the package is what is spooled, so the count is
  the spool.
- A package that was never measured against a budget before is now refused past 512 MB by default.
