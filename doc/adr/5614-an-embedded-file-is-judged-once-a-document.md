# 5614 — An embedded file is judged once a document, by its stream and the nesting depth

Session 2676. Status: **accepted**.
Context: review 2500, W10; review 2498's R04 and R07; ADR 2448 (`Document::derived`), ADR 2803.

## Context

`embedded-files/embedded-file-is-itself-pdfa` (ISO 19005-2 section 6.8, ISO 19005-4 section 6.9)
decodes each `/EF` stream, opens it and runs the whole table over it — once per file specification.
N specifications naming one stream were N full validations, N^2 one embedding down; the row's
exemption pass, the converter's `embedded_file_fails` (once per holder) and the conversion's second
validation each paid it again.

## Decision

The verdict for one stream — the sentence to record, or none — is a function of the stream's bytes
and of how deep the judging report is nested (past `MAX_EMBEDDING_DEPTH` no nested check runs). It
is kept by `(stream object, depth)` in a memo on the document (`Document::derived`, ADR 2448), and
recorded at every specification that names the stream, so the population and the report are as
before. The memo lives on the document rather than the `Examination` so that `embedded_file_fails`,
which has no examination, shares it; that keeps the converter's call site, in lane 4's module,
untouched. Its lock is never held across the nested check, which opens a different document.

**Not added: an allowance on the number of distinct embedded files.** With the memo, the work is
one judgement per distinct stream the file carries, each of which is bytes in the file; what a
stream decodes to is bounded where decoding is (review 2490, N06), not here. The finding's
suggested allowance would refuse a valid portfolio past a figure nobody has argued.

## Consequences

- Two thousand specifications naming one stream judge it once, counted by a test-only counter; the
  converter's question afterwards judges nothing. With the memo planted out, 2 000.
- A stream written directly in an `/EF` dictionary has no identity and is judged where it stands:
  ISO 32000-2 §7.3.8 makes every stream indirect, and N direct copies are N times the bytes.
