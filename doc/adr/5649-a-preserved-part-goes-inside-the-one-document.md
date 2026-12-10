# 5649 — A preserved page's Part goes inside the root's one Document

Session 2680. Status: **accepted**. Context: review 2370 finding T04; ISO 32000-2 §14.7.2 Table 354,
§14.8.6.1, Annex L Table L.2; ISO 14289-2 section 8.2.5.2.

## Context

The archive conversion's appended page describes what it preserved with a `Part` of `P`s, and put
the `Part` beside the producer's elements as another child of the structure tree root. The module
comment's argument — Annex L does not bind an element with no `/NS` — is right about the `Part` and
misses the root: a root whose only child is a PDF 2.0 `Document`, which ISO 14289-2 requires of every
PDF/UA-2 file, gained a second child. The premise holds.

## Decision

Where the root's `/K` names exactly one element by reference and its `/S` is `Document`, the `Part`
is that element's child and its `/K` gains it; the `Part` and its `P`s state the `Document`'s own
`/NS`, so they answer to the same table, which admits `Part` inside `Document` and `P` inside `Part`.
Anywhere else the root takes the `Part` as before, in the default namespace. A `Document` reached
only through a role map is not recognised; that is a further reading, not taken here.

## Consequences

`tagged::tests::a_root_of_one_document_keeps_it_alone_and_the_part_goes_inside` holds the two
shapes of `/K` that name one `Document`, and the two that do not.
