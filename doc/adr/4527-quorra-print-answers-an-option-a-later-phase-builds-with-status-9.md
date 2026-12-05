# 4527 — `quorra-print` answers an option a later phase builds with status 9

Session 2534. Status: **accepted**. Builds RFC 0017 §4.2's command line for silent mode.

## Decision

1. **Built**: `--printer`, `--copies`, `--duplex none|long|short`, `--pages 1-3,7`,
   `--paper A3|A4|A5|Letter|Legal|Tabloid`, `--dpi` (fallback regions; 300 where absent, RFC 0017
   §2.3's column — reading the printer's own resolution is owed), `--jpeg-passthrough` (ADR 4493),
   `--restrictions off|warn|ask|on` (Table 22's bits 3 and 12 *and* ADR 4337's losses),
   `--dry-run OUT`, `--report text`, `--help`. `--name value` and `--name=value` are one option.
2. **Not built, said**: `--choose`, `--wait`, `--raster`, `--route`, `--uri`, `--pdl`,
   `--max-spool`, `--no-fallback`, `--collate`, `--tray`, `--scale`, `--n-up`, `--password-stdin`,
   `--report json` and `--paper auto` exit **9**, "not built yet", naming phase 3, and print
   nothing. §4.2's table has no status for this; 9 is added because a status already meaning
   something else (2, usage) would tell a script the line was malformed when it was well formed.
3. **Statuses** as §4.2: 0 spooled (or written), 1 spooled with warned losses, 2 usage, 3 cannot
   open (a password-protected document is 3 until `--password-stdin`), 4 a restriction, 5 losses,
   7 printer not found or the job refused (and, off Windows, any spool, said). 6 and 8 belong to
   phase 3's options. With several documents, each is its own job and the exit status is the
   largest of theirs.
4. **The report** is text on standard output, a line a fact: the document, RFC 0017 §4.4's
   confinement sentence on every run, the pages and their source, each setting and its source,
   the interpretation's reports, each fallback region (page, rectangle, pixels, bytes, §3.5's row),
   the package's size, each loss printed with or refused, the printer, the queue's `DEVMODE`, and
   what was spooled, then `status: N`.

## Consequences

Phase 3 removes names from `LATER` in `options.rs` as it builds them; a test holds `--choose` to 9.
