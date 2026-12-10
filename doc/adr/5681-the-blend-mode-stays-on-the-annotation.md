# 5681 — A written appearance leaves `/BM` on the annotation

Session 2684. Status: **accepted**. Context: ADR 5648's open case; ISO 32000-2 §12.5.2 Table 166,
§12.5.5; Errata Collection 3 (Issues #23, #34; ADR 3581).

## Context

ADR 5648 writes the annotation's `/CA` and `/ca` into the appearance stream the conversion writes,
because Table 166 says they "shall not be used if the annotation has an appearance stream", and
left `/BM` "as written", taking it to fall under the same sentence. The premise does not hold.

## Decision

No change. `/BM`'s own row in Table 166 has no such condition — "the blend mode that shall be used
when painting the annotation onto the page" — and §12.5.5 composites the appearance "using the value
of the BM entry in the annotation dictionary" (pdf-issues #850's words, ADR 3581). §12.5.2's list
of keys a reader ignores beside an appearance dictionary named `BM` until Errata Collection 3 struck
it; `pdf_model::annotation::blend_mode` already reads it on both paths for that reason. The
conversion keeps `/BM` on the annotation dictionary (restating only an undefined name as `Normal`),
so every reader of the output blends the written appearance by it. Writing it into the stream as
well would blend the marks twice, the second time against a backdrop that already holds the first.

## Consequences

`/CA` and `/ca` move into the stream and `/BM` stays where the producer wrote it; the two rules are
the two rows of Table 166 read separately.
