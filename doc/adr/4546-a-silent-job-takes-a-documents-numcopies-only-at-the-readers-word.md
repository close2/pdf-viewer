# 4546 — A silent job takes a document's `/NumCopies` only at the reader's word

Session 2537. Status: **accepted**. Decides record 2534's open point; amends ADR 4526 point 3 for
`/NumCopies` alone.

## Context

Table 147's `NumCopies`: "The number of copies that shall be printed when the print dialog is
opened for this PDF file." ISO 32000-2 states no range (ISO 32000-1's "Values outside this range shall be ignored" named none either, and
XFA 3.3's `numberOfCopies` states 2 to 5 for its own grammar, not for PDF). A silent job opens no
print dialogue, so the clause does not reach it; ADR 4526 took the entry anyway as a default.

## Decision

1. **Not a ceiling.** Any bound would be a number this tree invented, and the specification gives
   none to derive.
2. **The reader's word.** A document asking for copies asks the reader to spend paper, and under
   `CLAUDE.md`'s restrictions principle what a document asserts is the reader's to set. A silent job
   cannot ask, so it prints the queue's count (or `--copies`) and says the request: "the document's
   /NumCopies asks for N: a silent job prints a document's copy count only where --copies states
   it, or under --choose, where the dialog offers it". Under `--choose` the request seeds the
   dialog's copies — the very case §12.2 states — where the reader sees it and may change it.
3. **`/Duplex` and `/PrintPageRange` are kept** as ADR 4526 has them: their clauses are also the
   dialogue's, but neither prints more than one copy of the producer's pages, and the report says
   each with its source.

## Consequences

`print-windows`' CI fixture states `/NumCopies 2`; its silent print now prints one copy, which
"Microsoft Print to PDF" would not have shown either way.
