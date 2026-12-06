# 4754 — Part 2's containment is ISO/TS 32005's Table 5

Session 2568. Status: **accepted**. ISO 14289-2 section 8.2.4; ISO/TS 32005:2023 clauses 5.2 and
7.2, Tables 4 and 5; ISO 32000-2 Annex L.

## Context

Section 8.2.4's last paragraph binds role-mapped types to "the containment rules specified in ISO/TS
32005:2023, Clause 7". Record 2564 left that paragraph unread.

## Decision

`pdfua::containment` reads Table 5 for a part 2 file. The table was transcribed row by row into
`containment/table.rs`. Its Children and Parents columns were checked against each other by script
and agree entry for entry, so only the Children column is kept. For each element and its parent
element, both read after role mapping into the PDF 1.7 or PDF 2.0 namespace, it reports
(`Unmet::Containment`):
- a child that the parent's row does not list;
- a child listed `0..1` that stands under the parent more than once.

A numbered heading is read as the table's `Hn`.

**One table for standard and mapped types alike.** Clause 7.2 binds "PDF 1.7 elements and PDF 2.0
elements" and adds that the rules "shall also apply to structure elements that are role mapped".
Annex L binds the PDF 2.0 elements of every file, and Table 5 agrees with it for those elements. So
a standard child under a standard parent is held to Table 5 too.

**Not read**:
- `ø*`, which applies only where the parent "is used as a grouping level element". That is a reading
  of how the parent is used.
- `‡` and the `[a]`/`[b]` notes, which refer to a type's own description (section 8.2.5).
- `content item`, because the sentence binds only the elements a type holds.
- The root's `Document`, which is section 8.2.5.2's (`Unmet::DocumentRoot`).
- `MathML` and foreign elements.

The `WP`/`Figure` pair, printed `c` in both columns, is a value Table 4's legend does not define. It
is read as `‡`, so it is not refused.

**Clause 5.2's exemption** covers a tree whose role maps name only PDF 1.7's namespace. Section
8.2.5.2 puts a part 2 file's `Document` in PDF 2.0's namespace, so the exemption covers only files
that already fail.

## Consequences

The corpus run found nothing new, either among the inputs veraPDF fails or among those it passes.
veraPDF reports its containment findings under section 8.2.5's rule numbers, and none of the 60
inputs is a Table 5 breach.
