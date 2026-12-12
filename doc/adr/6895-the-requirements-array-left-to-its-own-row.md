# 6895 — The requirements array left to its own row

Session 2836. Status: **accepted**. Context: ADR 6853. Clauses: ISO 32000-2 Table 275 and §12.11.6;
ISO 32000-1 section 12.10; ISO 19005-2 section 6.11 (paraphrased, ADR 0187). Code:
`crates/pdf-archive/src/version_survey.rs` (`kept_out_of_every_part_two_file`). Tests: one in
`crates/pdf-archive/tests/version_survey.rs`, one in `crates/pdf-archive-convert/tests/archive.rs`.

## Context

`6-12-t01-fail-a` (PDF/A-4) stops on the header at part 2 for a `Navigation` requirement, a type
Table 275 adds; ISO 32000-1 section 12.10 defines `EnableJavaScripts` alone. ISO 19005-2 section 6.11
keeps the catalog's `/Requirements` out of every PDF/A-2 file, and the converter removes it
(`Rewrite::RequirementsDictionary`).

## Decision

**The survey of what a PDF/A-2 file may hold does not enter the catalog's `/Requirements`**, as
ADR 6853 has it not enter `/Encrypt`. The array leaves the file by its own row, so the header has
nothing of it to answer for.

## Consequences

`6-12-t01-fail-a` leaves the header's row.
