# 4642 — Part 1's tables, lists and contents are read as ISO 32000-1's Tables 333, 336 and 337 describe them

Session 2551. Status: **accepted**. Record 2547's left item 2; ADR 4609; ISO 14289-1 sections 7.1,
7.5 and 7.6; ISO 32000-1:2008, 14.8.4.2, 14.8.4.3.3 and 14.8.4.3.4.

## Context

`pdf_model::pdfua::check` read no nesting of part 1's structure, and 33 of the veraPDF corpus's part
1 inputs it passed failed one of veraPDF's 7.2 nesting rules. ISO 14289-1 section 7.1 asks that all
real content be tagged as ISO 32000-1:2008, 14.8 defines; section 7.5 binds table headers to Table
337, section 7.6 binds lists to 14.8.4.3.3 and Table 336 and asks for `LI` items. ISO 32000-1's own
words differ by rule, and a "should" is not a requirement.

## Decision

`pdfua::nesting` (part 1 only) reads, after role mapping, over element children:

| veraPDF rule | clause text | verdict |
|---|---|---|
| 7.2-3, -11 to -14, -16, -39 | 14.8.4.3.4: Table 337's types "shall be used"; a `Table` holds one or more `TR`, or an optional `THead` followed by one or more `TBody` and an optional `TFoot`, and may have a `Caption` first or last | checked: the two forms, never mixed, one `THead` and one `TFoot` at most, at least one `TR` or `TBody`, `THead` before `TBody`, one `Caption` at an end |
| 7.2-4 to -7, -36 to -38 | `THead`, `TBody`, `TFoot` are groups of rows of a table | checked: in a `Table`, holding `TR` alone; a `TR` in a `Table` or a row group |
| 7.2-8, -9, -10 | `TR` may contain `TH` and `TD`, the cells | checked both ways |
| 7.2-17, -18, -20 | Table 336: `LI` a member of a list whose children may be `Lbl` and `LBody`; `LBody` the content of a list item | checked |
| 7.2-19, -40 | Table 336: an `L`'s children "should be" an optional `Caption` and `LI` | **a "should"; not checked** |
| 7.2-26 to -28 | Table 333: a `TOC` is made up of `TOCI` and nested `TOC`; a `TOCI` a member of one | checked; **no `Caption` in a `TOC`**, which the table does not name and veraPDF admits first |
| (none) | Table 333: a `TOCI`'s children may be `Lbl`, `Reference`, `NonStruct`, `P`, `TOC` | checked; veraPDF reads no such rule |
| 7.2-15, -41 to -43 | cell intersection and row and column counts | not nesting; left |

`TFoot`'s place among the `TBody` is not fixed by the sentence and is not read; `NonStruct` is not
seen through, since Table 333 names it as a `TOCI` child. An element of no standard type is section
7.1's role-map question and is neither judged nor judged by.

## Consequences

Over the PDF/UA samples, 25 of record 2547's 162 leave the list; two veraPDF `pass` inputs
(`7.2-t26-pass-a`, `7.2-t27-pass-a`, a `Caption` first in a `TOC`) are a disagreement taken to the
clause, held to ISO 32000-1's table. Whether a writer keeps a claim on an output this check now
refuses (a split leaving a `THead` without its `TBody`) is the PDF/UA corpus walk's to read. Part 2 reads ISO 32000-2's Annex L and is not this module's.
