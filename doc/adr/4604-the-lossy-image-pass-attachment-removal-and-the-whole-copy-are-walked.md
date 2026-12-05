# 4604 — The lossy image pass, attachment removal and the whole copy are operations of the walk

Session 2546. Status: **accepted**, built. Context: ADR 4581; record 2543's left finding 5;
`doc/todo/81` section 1; ADR 4219.

## Decision

`pdf_ua_claim.rs`'s operation list gains `optimize --images` (quality 75, the pass ADR 2138 asks
for by name) and `attachments --remove` (the first file of the inventory; the fixture gate removes
the file its own `--attach` wrote, the corpus walk the first a sample holds, and a sample with none
is a refusal). ADR 4219's whole copy is not a plan: it is `pdf_syntax::write::fresh_copy` with
nothing edited, run on every input, and it writes no report, so it has no loss to name — a copy
that does not keep the claim and meet the part is the third outcome, and a kept one goes to
veraPDF like any other.
