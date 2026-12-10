# 5805 — A `/Filter` chain past sixty-four stages is cut before any stage runs

Session 2700. Status: **accepted** and **built**. Context: ISO 32000-2 §7.3.8.2 (Table 5), §7.4.1,
CLAUDE.md principle 3; review 2490 finding N07, review 2498's R03.
Code: `crates/pdf-syntax/src/document/decoding.rs` (`MAX_FILTER_STAGES`, `stated_stages`,
`Document::stages_within_bound`, `stated_chain`, `filter_chain`), `crates/pdf-syntax/src/filter.rs`
(`Pumping::of`), `crates/pdf-syntax/src/xref.rs` (`decode_direct`), `crates/pdf-syntax/src/repair.rs`
(`FILTER_CHAIN_STAGES`), `crates/pdf-archive/src/repairs.rs` (`CUTS`).
Tests: `pdf-syntax` `tests/filter_budgets.rs`'s
`a_chain_past_the_stage_bound_is_refused_before_any_stage_runs`, `a_chain_at_the_stage_bound_is_run`.

## Context

A `/Filter` array was bounded only by `max_array_len` (2^20). The pumped route allocates an 8 KiB
link and a decoder engine for every stage but the last, so 2^20 three-byte names asked for 8 GiB
before a byte was decoded. `ChainBudget` charges output bytes, not stages.

## Decision

1. **A chain of more than 64 stages is a cut**, `syntax/filter-chain-stages`, asked of the
   `/Filter` value's length before any element is resolved or copied, in `stated_chain` and
   `filter_chain` — the two places every route reads a chain — and recorded on the document's
   channel. The refusal is `StreamRefusal::Cut`, not a `MalformedChain`: Table 5 sets no length,
   so the file broke nothing, and the bound is this reader's (Q1746: a cut reads as "not fully
   read"). `stated_chain` and `filter_chain` now answer `StreamRefusal`, which carries both.
2. **The figure is a choice**: Table 6 names ten filters and §7.4.1's cascades are two long; 64
   stages of links come to half a mebibyte.
3. `Pumping::of` refuses a longer chain too, so the bound on a `Pump`'s links holds where the chain
   is made; a cross-reference stream's chain (no channel yet) is not read past it.

## Consequences

- A stream naming 65 stages is refused by name on every route; `pdf-archive` reads the cut.
