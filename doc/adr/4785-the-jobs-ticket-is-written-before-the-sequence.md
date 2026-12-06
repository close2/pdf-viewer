# 4785 — The job's ticket is written before the sequence it is attached to

Session 2572. Status: **accepted**. ADRs 4339, 4705; review 2572 finding 5.

## Decision

The package's items are written in the order content types, package relationships, the job's
`PrintTicket`, the sequence's relationships, the `FixedDocumentSequence`, the `FixedDocument`, then
each page with its own ticket before it. ECMA-388 section 17.1: "`PrintTicket` parts SHOULD be
written to the package before the part to which they are attached" [S10.2], and the relationship
attaching one before that part or close to it [S10.3]. A consumer that prints the package as it
arrives — the reason clause 17 exists — has the copies, duplex and paper before its first page.
The reader finds parts by name, so nothing reads the order back.
