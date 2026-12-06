# 4710 — `--no-fallback` refuses a region the oracle would draw, naming each

Session 2560. Status: **accepted**. RFC 0017 section 3.8's "a job asked for `--no-fallback`
refuses instead of drawing one (exit status 5)" and section 4.2's row.

## Decision

1. **The package is written as always, and its fallbacks decide**: under
   `PrintJob::set_no_fallback(true)` (`quorra-print --no-fallback`) a package whose writer placed
   any region as the oracle's raster stops with `Status::Refused`, code 5, before check 3's
   read-back and before the losses are decided. Nothing is sent and, under `--dry-run`, nothing is
   written.
2. **Each region is named** as the report's `refused: fallback: …` line: its page, whether it is
   the whole page, its rectangle in points, its pixels and bytes, and the section 3.5 row that
   forced it — the same words the text report gives every fallback, from one function
   (`fallback_lines`).
3. **A fallback is not a loss** (section 3.8: "the oracle drew it"), so the reader's level does not
   enter: `--no-fallback` refuses whatever `--restrictions` says, and a page with no fallback prints
   under it unchanged.
4. **No C setter**: RFC 0017 section 4.1's list of `quorra_print_job_set_*` names none for it, and a
   function added later costs a compiled caller nothing (ADR 0247 point 1). The library's setter is
   public, so a host on Rust has it now.
