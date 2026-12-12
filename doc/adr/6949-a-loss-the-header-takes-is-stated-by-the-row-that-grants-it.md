# 6949 — A loss the header takes is stated by the row that grants it

Session 2843. Status: **accepted and built**; its last consequence is answered by ADR 6973. Context: ADRs 2562, 2591, 4942, 6917. Clauses: ISO
32000-2 Table 57's `/HTO` "(PDF 2.0)"; ISO 19005-2 sections 6.1.2 and 6.2.4.3 (paraphrased, ADR
0187). Code: `crates/pdf-archive-convert/src/config.rs` (`row_stating`), `src/lib.rs`
(`lowered_at_a_loss`, `lowered_and_stated`, `header_unstated`), `src/prepare/appended_pages.rs`
(`lowered_graphics`), `src/statement.rs` (`GraphicsEntry::requirement`). Tests: two in
`tests/archive/statement.rs`.

## Context

ADR 6917 let the header's decision take the loss `halftone` for a PDF 2.0 source's `/HTO` at part
2, granted by the part 2 halftone row. `no-data-loss` and `state-every-loss` answer that row with
`try = ["append-statement", "discard"]`, yet the appended page listed nothing: its halftone entries
are read off the rows the input fails, and the `/HTO` row binds only at part 4. So the key went at
the loss the operator asked to see stated, and only the report and the history named it.

## Decision

**A loss the header takes is stated where the row granting it states it, by that row's path.**
`config::row_stating` finds the row: one binding at the target whose `discard` step is
`append-statement` at a site whose decision-table answer costs the loss, the same reading
`Configuration::authorisations` grants the loss by. Each key the lowering takes off at such a loss
becomes a halftone entry like a row's, one per object, in the words of the row whose entry the key
is, with the granting row's *tried before*. The entry names the header's requirement,
`file-structure/file-header`, whose rewrite takes the key; `GraphicsEntry` now carries that
requirement beside the row it is worded by, and for a row's own entry the two are one.

The page is composed before the decisions, so it reads the header's decision from its two
conditions: a `%PDF-1.7` header written, and a lowering naming a loss (`lowered_at_a_loss`, which
`unmapped-structure-type`'s entry now reads too). Where no page is composed, the header's decision
is answered as at the row: handed to the row's next step with the composition's sentence in the
report's `unstated`, or refused with it where the row names no next step.

## Consequences

Under both profiles a 2.0 source's `/HTO` at 2b and 2u is listed on the appended page; one with no
output intent for the page to paint under goes to `discard` and says why. The header takes no other
loss a row grants: `unmapped-structure-type` is the profile's own key (ADR 4942), and the other keys
the lowering takes off cost none. The rows whose loss each document decides (`decision::conditional`,
`steps::A_LOSS_DECIDED_PER_DOCUMENT`) still pass `append-statement` over for `discard`: their losses
are decided from the preparation, after the page, and reading them early would restate each row's
decision. They are the next question for this page.
