# 4806 — One empty PrintTicket is shared by the document and each page without settings

Session 2575. Status: **accepted**. ADRs 4705, 4785; review 2572 finding 7.

## Context

Section 17.1's list is introduced by "if the OpenXPS Document is interleaved, these rules SHOULD
be followed", and one of them is: "If no `PrintTicket` settings are specified for a
`FixedDocumentSequence`, `FixedDocument`, or `FixedPage` part, an empty `PrintTicket` part SHOULD
be attached to the part" (\[S10.4]). Section 17.1.1: "It is RECOMMENDED that one empty
`PrintTicket` be shared for all parts that attach an empty `PrintTicket` \[S10.6]. The content of
an empty `PrintTicket` is implementation-defined".

Whether this package is interleaved is the question the clause turns on. A piece is "A portion of
a part", and the writer writes every part whole; but section 17.1.2's single-threaded scheme
"interleaves parts so that each part that is required to consume a single page ... is contained in
the package in its entirety", so ordering whole parts for a consumer reading the package as it
arrives is interleaving in the clause's own use, and ADR 4785 already orders the job's ticket for
that consumer. The rules bind the package that ADR made.

## Decision

1. One part, `/Documents/1/Metadata/Empty_PT.xml` (section 9.1.11's \[S2.32] name for a ticket of
   a particular document or page), a Print Schema `PrintTicket` with no feature and no parameter
   (`ticket::empty`), with the ticket content type by name.
2. The `FixedDocument` relates it, written before the document with its relationships part; each
   page that has no ticket of its own (ADR 4705's device profile) relates it from its relationships
   part. The sequence keeps the job's ticket.
3. The reader takes a page ticket with no child as no setting.

## Consequences

A ticket stating nothing changes nothing a consumer merges it over, and a streaming consumer knows
each part's settings when the part arrives. Every page now has a relationships part. Test:
`package_parts.rs` `the_document_and_each_page_without_settings_relate_one_shared_empty_ticket`
(failed first). CI's print loop is the Windows reading.
