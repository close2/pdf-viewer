# 4808 — The package writes no core properties part

Session 2575. Status: **accepted**. Review 2572 finding 9.

## Context

Section 17.3: "OpenXPS Documents use the Core Properties part described in the OPC. The core
properties specified in that part SHOULD refer to the entire fixed payload, including the root
`FixedDocumentSequence` part and the compilation of all `FixedDocument` parts it references
\[S10.17]." The sentence binds what a core properties part says: that its title, creator and dates
are the whole payload's rather than one document's. OPC makes the part optional, and ECMA-388 asks
for none.

## Decision

No core properties part is written; \[S10.17] is not reached, and the review's row is restated so.
A job prints a document; the properties a reader might want (its `/Info` title, its XMP) are not
what the writer is given, and inventing them from the file name would state what no producer did.

## Consequences

Nothing changes on paper. Reopened if the job is handed the document's metadata, when the part
would state it for the whole payload.
