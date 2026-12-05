# 4581 — The PDF/UA corpus gate: our check and veraPDF both, every operation, three outcomes

Session 2543. Status: **accepted**, built. Context: `doc/todo/81` sections 3 and 4 step 2; ADR
4346; `CLAUDE.md` principle 5; ADR 2656 (`tools/places.sh`).

## Context

The gate `crates/pdf-transform/tests/pdf_ua_claim.rs` read hand-built fixtures only. The PDF
Association's PDF/UA reference suite, its techniques-for-accessible-pdf repository and the veraPDF
corpus's `PDF_UA-1` and `PDF_UA-2` directories are on this machine under their own licences; none
may be committed.

## Decision

1. `tools/places.sh` names the samples `PDF_UA_SAMPLES`. The walk
   `every_operation_over_the_pdf_ua_corpus_keeps_the_claim_or_names_the_loss` is `#[ignore]`d
   and passes, saying so, where the samples or `verapdf` are absent.
2. An input is walked only where **both** readers find the part it claims met: `pdfua::check`
   and veraPDF at the claimed part's flavour. Every disagreement about an input is printed. One
   that veraPDF fails and we pass is our check's coverage, which is narrower than the part by
   design (its module documentation lists what it reads); one that we fail and veraPDF passes is
   a reading to take to the clause (ADR 4580 is the first).
3. Each input runs through every operation the fixture gate lists. An output is (a) where it keeps
   the identification, `pdfua::check` finds the part met and veraPDF passes it; (b) where the
   identification is gone and the report names the loss; a refusal writes nothing and is counted
   apart. Anything else fails the gate, with veraPDF's rule identifiers where it was veraPDF that
   failed the output: veraPDF is evidence about our reading, never the definition, and a held
   disagreement is recorded with its clause, never silenced.
