# 5846 — The confined worker's memo of broker offers is a map of at most 4096 requests

Session 2705. Status: **accepted** and **built**. Context: CLAUDE.md principle 3; review 2492
finding U09, review 2498's R06; ADR 3067 (one character per request for a substituted composite
font). Code: `crates/pdf-font/src/provider.rs` (`Offers`, `MAX_OFFERS_HELD`, `offered`).
Test: `pdf-font` lib `provider::tests::offers_past_the_memos_bound_are_answered_and_not_kept`.

## Context

`OFFERS` was a process-static `Vec` searched linearly and never evicted. Its comment bounded it by
the description, but since ADR 3067 a key may carry one character a substituted composite font
shows and its face lacks, so a document showing 2^16 such characters made 2^16 keys, each lookup
scanned them all, and each new answer was compared byte for byte against every held program.

## Decision

1. **A map keyed by the request**, so a lookup is one hash, not a scan.
2. **At most `MAX_OFFERS_HELD` (4096) requests are remembered.** Past it a request is still asked
   and answered, and only not kept: the cost of a document that names more is one round trip per
   request, never a memo that grows with the document in a worker that outlives it. The
   descriptions alone (five families, the styles `substitute::Style` reads, the collections) are
   well inside the figure, which is this reader's.
3. **Programs are held once each by the broker's name for them**, and an answer is compared with
   the one program held under its name, so each answer costs at most one comparison of its bytes —
   the bytes that crossed the wire for it.

## Cost

A worker past the bound asks its broker again for a request it has already asked. Clearing the memo
per document was the other construction the finding offered; it would make a reused worker ask
again for every face on every document, which the memo exists to prevent.
