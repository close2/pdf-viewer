# 5624 — A parent tree array is never sized from the file's identifier

Session 2677. Status: **accepted**. Context: review 2500 finding W03; ADR 2674; ISO 32000-2
§14.7.5.4.

## Context

`archive/parent_tree.rs` rebuilds a page's sequences entry by putting each claimant at its
marked-content identifier's place, and grew the array to whatever identifier an element claimed:
`/MCID 4000000000` asked for four thousand million slots and aborted the process.

## Decision

The array is never grown past `MOST_SEQUENCE_SLOTS`, the structure walk's own bound on elements and
items (2^20). An item claimed past it is refused by name (`IDENTIFIER_TOO_LARGE`), as the walk's
other bounds are. §14.7.5.4 indexes the array by the identifier, so a shorter array is not a
smaller answer to the same question; the refusal is the honest one. A producer's array already
that long is read, not grown, and kept where it is right.

The finding proposed the content's own count of sequences as the bound. It is not one: identifiers
need not be dense, and one `BDC` can state the large identifier as cheaply as the element does.

## Consequences

`parent_tree::tests::an_identifier_past_the_slots_is_refused_rather_than_sized_from` holds both
sides of the bound. The redaction's copy of the same resize (`redact.rs`) is the redaction lane's.
