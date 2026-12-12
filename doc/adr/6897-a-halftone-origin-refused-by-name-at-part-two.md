# 6897 — A halftone origin refused by name at part 2

Session 2836. Status: **superseded by ADR 6917**. Context: ADRs 2034, 4815, 6853. Clauses: ISO 32000-2 Table 57's
`/HTO` "(PDF 2.0)" and §10.6; ISO 19005-2 sections 5.1, 6.1.2 and 6.2.5 (paraphrased, ADR 0187).
Code: `crates/pdf-archive-convert/src/lowering.rs` (`refused_by_name`). Test: one in
`crates/pdf-archive-convert/tests/archive.rs`.

## Context

`6-2-5-t01-fail-b` (PDF/A-4) states `/HTO`. The halftone origin places a press's screen; nothing a
screen shows moves without it. ADR 2034 takes it off at part 4 as the loss `halftone`, which an
operator authorises.

## Decision

**The key stays refused at part 2, now by name.** Taking it off is the same loss, and the header's
decision takes no loss but `unmapped-structure-type` (ADR 4815), which it reads without the
operator's authorisations. Taking `halftone` there means the header reading them, its own build.

## Consequences

No source moves. The reason is in the report.
