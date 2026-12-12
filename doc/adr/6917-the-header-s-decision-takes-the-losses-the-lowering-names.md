# 6917 — The header's decision takes the losses the lowering names

Session 2839. Status: **accepted and built**; its last consequence is answered by ADR 6949. Supersedes ADR 6897. Context: ADRs 2034, 4815, 4942.
Clauses: ISO 32000-2 Table 57's `/HTO` "(PDF 2.0)" and §10.6.1; ISO 19005-2 sections 5.1 and 6.1.2
(paraphrased, ADR 0187). Code: `crates/pdf-archive-convert/src/lowering.rs` (`Lowering::losses`,
`Removed::HalftoneOrigin`) and `src/lib.rs` (`lowered_losses`). Test: one in `tests/archive.rs`.

## Context

ADR 6897 refused `/HTO` at part 2 because the header's decision took no loss but
`unmapped-structure-type`. The decision did read the operator's authorisations: `decision::losing`
with `plan.authorised`, as every row does. What it could not hear was any other loss, because the
lowering answered one yes-or-no, `loses_structure_types`. So a key whose removal costs a loss had
to be refused before the decision was asked.

## Decision

**The lowering names the set of losses a `%PDF-1.7` header takes, and the header's decision asks
that set of the authorisations, in the one place it already did.** `Lowering::losses` holds
`unmapped-structure-type` where an element stays unmapped, and the loss of each key it takes off
where that key costs one. `/HTO` is such a key: `Removed::HalftoneOrigin`, removed by part 4's own
rewrite, `HalftoneOriginRemoved`, at part 4's loss `halftone` (ADR 2034). Authorised, the file is
written at 2b and 2u with the key gone. Unauthorised, it is refused naming `halftone`. The report's
`past_iso_32000_1` line and the file's history name the key and the loss either way.

At part 2 a `discard` at `graphics/halftone-type-is-one-or-five` grants `halftone`, as before. The
HTO row binds only at part 4, so a `discard` there grants nothing at part 2. Every shipped profile
answers both rows alike.

## Consequences

No other header refusal names a loss in the catalogue. A structure destination elsewhere or alone,
`/UseBlackPtComp ON` or `OFF`, an annotation blend mode other than `Normal`, and page intents that
differ each change what a reader does. Associated files wait on Q2332. Under `append-statement`
the appended page does not list a part 2 `/HTO`, since the statement is keyed by the part 4 row.
The report and the history state it.
