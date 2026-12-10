# 5870 — A page object states `/Type /Page`, and the converter writes it

Session 2708. Status: **accepted**.
Context: ISO 32000-2 §7.7.3.3 Table 31 and §12.7.7; ISO 32000-1:2008 Table 30 and 12.7.6; ISO
19005-2 and ISO 19005-4 section 5.1; ADR 5821 (the cross-check that found it); ADR 2608 (the same
argument for a font's `/Type`); ADR 0305 (how `pdf_model` reads a leaf).

## Context

ADR 5821's cross-check found 8 outputs veraPDF could not parse: the format corpus's
`T02-03_001_page-object-no-type` and `T02-03_002_page-object-wrong-type` (`/Type /Font`) at four
targets each. This reader draws every `/Kids` dictionary that states no `/Kids` and does not declare
`/Type /Pages` as a page (ADR 0305), the validator judged nothing about the entry, and the converter
copied the page as it stood.

## The reading

Table 31's `/Type` row: "( Required ) The type of PDF object that this dictionary describes; shall be
Page for a page object or Template for an invisible Template page". §12.7.7 keeps the second value out
of the tree: such pages are referenced from the `Templates` tree and "shall have an object type of
Template rather than Page and shall have no Parent". So a leaf of the page tree shall state `Page`.
ISO 32000-1:2008 says the same (Table 30, 12.7.6). ISO 19005-2 and ISO 19005-4 section 5.1 hold a file
to its base standard, which is where the page tree rows already sit.

## Decision

1. **A row**, `file-structure/page-object-states-type-page`, `Clauses::both("5.1", "5.1")`, carried
   by both parts' 5.1 sentence: every leaf a node's `/Kids` names, read as `each_page_tree_node` reads
   a node, states `/Type /Page`; one finding per leaf, a leaf named from two parents named once.
2. **Its remedy**, `Rewrite::PageTypeStated` (`page-type-stated`), mechanical: the name `Page` is
   written into each page object the row named, replacing what was there — the entry holds one value
   for a page in the tree, and the page written is the page this reader drew by its place in it, as
   ADR 2608 argued for `/Type /Font`. A page written directly inside its parent's `/Kids` (Table 30
   asks an indirect reference) is refused by name.

## Consequences

The two hand-built sources convert with the name written. Their remaining veraPDF reading is the
record's.
