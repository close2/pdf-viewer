# 4885 — Annex L's Table L.2 is Table 5's PDF 2.0 half, under its errata, and every row is tested

Session 2585. Status: **accepted**. ISO 32000-2 Annex L, Tables L.1 and L.2, §14.8.4.2; ISO 14289-2
sections 8.2.4 and 8.2.5.1; ISO/TS 32005:2023 clause 7.2, Table 5; pdf-issues #83 and #440.

## Context

The brief asked for part 2's containment check built from Annex L's table as data, every row tested.
ADR 4754 had already built it from ISO/TS 32005 Table 5 (`pdfua/containment/table.rs`, a data table
read by one function, no match per type), and said Table 5 agrees with Table L.2 for the PDF 2.0
elements without showing the comparison. Annex L binds on its own: "Elements in the standard
structure namespace for PDF 2.0 shall not have child or parent elements in the standard structure
namespace for PDF 2.0 that are not explicitly listed in Table L.2", and ISO 14289-2 section 8.2.5.1
binds usage to ISO 32000-2 and ISO/TS 32005 both. So a disagreement would mean a pair both must read.

## Decision

**The comparison, by script**, parsed Table L.2 from `doc/md/ISO_32000-2_sponsored_EC3.md` (its
rows at lines 21109 to 22067) and compared it with `containment/table.rs`: Table L.2's 42 rows, 712 Children entries and 681
Parents entries against Table 5's 53 rows and 1189 pairs. Every pair L.2 lists is in Table 5 at the
same occurrence. Table 5 lists one pair of PDF 2.0 types L.2 does not: `Table` under `P`. Its 11
further rows are the PDF 1.7 types.

- **`P` > `Table`**: pdf-issues #83 amends Table L.2 to list it `0..n` in both directions (the
  erratum's annotation in the sponsored edition; `doc/errata-read.md`). The owner's rule (ADR 3581)
  makes the amended table the standard, so Table 5 and the amended L.2 agree and nothing changes.
- **`WP` > `Figure`**: both tables print `c`, which neither legend defines. ADR 4754 read it as `‡`.
  pdf-issues #440 replaces it with `0..n` in both columns, so `table.rs` now says `Occ::Any`. Both
  readings admit the pair; the entry now states the erratum's value rather than a guess.
- **`Artifact` > `Lbl`**: L.2's Children column lists it `0..n`, and `Lbl`'s Parents column omits
  `Artifact`. The sentence forbids only what is "not explicitly listed", and one column lists it, so
  it stays admitted.

So Table 5, as `table.rs` holds it, is Annex L's table for every pair of PDF 2.0 elements. Annex L
needs no table of its own.

**Every row tested, generated from the data**:
`every_row_of_table_5_admits_what_it_lists_and_refuses_what_it_does_not` builds a tree for each
parent row (a PDF 2.0 `Document` holding the parent). Each type is put in the namespace that defines
it, PDF 2.0's where both do. The test asserts three things for each row:
- every listed child stands once unrefused;
- a child listed `0..1` or `1` standing twice is refused as more than once;
- every other type of the table is refused as not listed.

A row edited out of the data, or an occurrence changed, fails by name.

## Consequences

No behaviour changes except the `WP`/`Figure` value, and no corpus input reaches it. The things
ADR 4754 did not read are still not read: `ø*`, `‡`, `[a]`/`[b]`, content items and `MathML`.
