# 4888 — A part 1 merge, and a filed annotation, keep one child under the root

Session 2585. Status: **accepted**. ISO 14289-1 section 7.1; ISO 32000-1:2008 14.8.4.2; ISO 14289-2
section 8.9.3.2; after ADRs 1474, 4358 and 4886.

## Context

ADR 4886 reads ISO 32000-1's "the structure tree root ... shall have only one child in its K
(kids) array" for part 1. The PDF/UA walk then found two writers that kept a part 1 claim while
writing a second child under the root. This was the walk's third outcome, a claim kept and not met:
- `merge` gave each source's top-level element its own place under the root. ADR 1474 wraps only
  PDF 2.0 `Document`s, because ISO 32000-2 binds nothing else.
- `attachments --attach --to-page` filed the annotation's element as the next sibling of the
  root's own child. The two corpus inputs it did this to are `7.2-t21-pass-a` and `7.2-t34-pass-a`.

## Decision

- **`merge`**: where the top-level elements come from more than one source, and a source claims
  ISO 14289-1, they are written inside one `Document` that states no `/NS`, so it is in the default
  namespace, PDF 1.7's (`structure::Carry::wrap_for_part_1`). This is ADR 1474's wrapper with no
  namespace. It is not written for a merge with no part 1 claim, which ADR 1474's test
  `documents_outside_the_pdf_2_0_namespace_are_not_wrapped` keeps. ISO 32000-2 binds no PDF 1.7
  element to one child under the root, so that output does not need it.
- **Filing** (`pdfua::filing`): where the anchor element is the root's own child, the annotation's
  element becomes the anchor's last child. Section 8.9.3.2 admits "a child or sibling of the
  applicable structure element", and the child is the place that adds no second top-level element.

The remedy keeps the claim, which the owner's order puts before a named loss.

## Consequences

`a_merge_declares_each_sources_language` now finds one `Document` under the root for both parts.
The attach test asserts the root keeps one child. A source whose own root held several crosses as
written, as ADR 1474 decided: the clause binds the file that held them.
