# 4431 — The overlay a redaction draws is a redaction artifact

Session 2520. Status: **accepted**, built. Context: review 2505's P07; ISO 32000-2 §12.5.6.23
(Table 195's `/RO`) and Table 363; ISO 14289-1 section 7.1; ISO 14289-2 sections 8.3.1 and
8.9.2.4.17; `doc/questions/A834`, `A842` (the producer's form, drawn after the removal).

## Decision

In a tagged document — the catalog states `/StructTreeRoot`, or `/MarkInfo /Marked true` — each
`q … /OverlayRO<n> Do Q` the redaction appends is enclosed in an artifact sequence: in a PDF 2.0
file `/Artifact <</Type /Pagination /Subtype /Redaction>> BDC … EMC`, and in an earlier one
`/Artifact BMC … EMC`, the same operator ADR 4429 writes for an emptied sequence. ISO 14289-2
section 8.9.2.4.17 NOTE 1 says the redaction artifact subtype applies "to redactions themselves
(e.g. black boxes resulting from the application of redaction annotations to the document)", and
section 8.3.1 asks that the artifact property list entry be present where it is semantically
appropriate; part 1 section 7.1 asks that content which is not real content be marked as an
artifact. The sequence draws nothing, so no mark is composed and A842's construction is unchanged.

An untagged document gets no sequence: it claims no part it could meet, and the content is drawn
exactly as before.
