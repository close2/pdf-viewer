# 6896 — A profile reference beside an embedded profile taken off in the lowering

Session 2836. Status: **accepted**. Context: ADRs 2083, 4718, 6853. Clauses: ISO 32000-2 Table
401's `/DestOutputProfileRef` "(PDF 2.0)" and §14.11.5; ISO 19005-2 sections 5.1, 6.1.2 and 6.2.3
(paraphrased, ADR 0187). Code: `crates/pdf-archive-convert/src/lowering.rs`
(`Removed::ProfileReference`), `Rewrite::ProfileReferenceBesideEmbeddedRemoved`. Test: one in
`crates/pdf-archive-convert/tests/archive.rs`.

## Context

ADR 2083 takes `/DestOutputProfileRef` off an intent that embeds its `/DestOutputProfile` where a
row of ISO 19005 forbids the key: at part 2 a PDF/X intent. A PDF 2.0 source's PDF/A intent
stating it stops on the header instead, which no row reaches.

## Decision

**The lowering takes the key off every intent that embeds its profile**, by ADR 2083's argument:
the profile the intent's colours are referred to is in the file either way. An intent embedding
none keeps the key and its refusal, named. A rewrite of its own, so that the row-driven one keeps
its sites.

## Consequences

`6-2-3-t04-fail-a` (PDF/A-4) leaves the header's row.
