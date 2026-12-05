# 4651 — A table's cells are read on its grid, and part 2 alone asks the grid be regular

Session 2552. Status: **accepted**. Record 2551's left item 2; ADR 4642; ISO 32000-1:2008 Tables 337
and 349; ISO 32000-2 Tables 384 and 385; ISO 14289-1 sections 7.1 and 7.5; ISO 14289-2 section
8.2.5.26.

## Context

veraPDF's PDF/UA-1 rules 7.2-15 (cells intersect) and 7.2-41 to -43 (columns of unequal rows, rows
of unequal columns) are read against part 1, whose text prints no regularity sentence; part 2's
section 8.2.5.26 does: "Tables shall be regular." and "Row groupings formed by THead, TBody and
TFoot structure elements shall be regular.", its notes reading regular as an equal number of
logical cells per row after the spans, and cells not spanning row groups.

## Decision

`pdfua::tables` lays each table out as §14.8.4.8.3's search and `structure::TableStack` do — rows
in tree order across the row groups, each cell at the first column no earlier row span holds, its
span placed whole — and reads, by rule:

| rule | clause text | verdict |
|---|---|---|
| 7.2-15, 8.2.5.26-1: cells intersect | Table 337: a `Table` is "A two-dimensional layout of rectangular data cells"; Table 349: a cell's `RowSpan` is "The number of rows in the enclosing table that shall be spanned by the cell", and likewise `ColSpan` | **a requirement in both parts**: two cells in one place are no layout of rectangular cells, and part 1 section 7.1 binds real content to clause 14.8 |
| 7.2-41, 8.2.5.26-2 (part): a span past the last row | Table 349, the same sentence: a table of one row has no second row to span | **a requirement in both parts** |
| 7.2-42, -43: rows of unequal width | part 1 prints no such sentence; a short row is still a layout of rectangular cells | **not a part 1 requirement**; veraPDF reads part 2's sentence into part 1 |
| 8.2.5.26-2 to -4: regular rows, regular row groups | part 2 section 8.2.5.26 | **checked for part 2** |
| 8.2.5.26-5, -6: headers determinable | part 2 section 8.2.5.26's header sentences over §14.8.4.8.3 | left: the search's verdict, not the grid's |

`/ColSpan` is read to 4096 columns, a bound on a number the document controls.

## Consequences

Over the PDF/UA samples, one part 1 input (7.2-t41-fail-a, a span past the table) and five part 2
inputs (8.2.5.26-t03, -t04) leave the list; four part 1 inputs (7.2-t42, -t43) stay, taken to the
clause. No veraPDF `pass` input is newly refused. Over the corpus walk no writer keeps a claim on an output
this check, or ADR 4650's, refuses: every operation's (c) is 0.
