# 4822 — Part 2's table headers are read where Table 384 decides them

Session 2577. Status: **accepted**. ISO 14289-2 section 8.2.5.26; ISO 32000-2 §14.8.4.8.3,
§14.8.5.7 (Table 384); ADRs 4651, 4756, 4766.

## Context

Section 8.2.5.26: "When a table contains header cells, that table shall provide sufficient semantic
information to accurately determine which table header cells … pertain to other cells as specified
in ISO 32000-2:2020, 14.8.5.7." ADR 4766 left the paragraph unread because "sufficient" depends on
what the cells mean. veraPDF fails 8.2.5.26-t05-fail-a and -t06-fail-a and our check passed both.

## Decision

`pdfua::headers::part_2` reads the three sentences that decide without asking what a cell means,
over `structure::TableStack`, which already lays out the grid and runs §14.8.4.8.3's search:

1. **`ScopeUndefined`** — Table 384: `Scope` is "[a] name whose value shall be one of the
   following: Row, Column, or Both". A `TH` stating another name (t05-fail-a states the empty name)
   has stated no scope the search can use.
2. **`NamesNoHeader`** — Table 384: each string of `Headers` "shall be the element identifier … for
   a TH structure element". An identifier no `TH` of the document states names nothing.
3. **`HeadersIncomplete`** — the clause's "the Headers attribute shall be present for all cells to
   which a header applies", which its NOTE 4 reads as "if the Headers attribute is used anywhere in
   the table, it is required for all cells in the table that have headers". Where a cell of a table
   states `Headers`, a `TD` stating none to which the search finds a header is the breach. Read over
   data cells only: a header cell's own headers reach a data cell through Table 384's recursion, and
   reading `TH` cells too would refuse t05-pass-b to -d, whose first-row headers state no `Headers`
   while the corner cell is (by assumption) a header of each.

Not read, as ADR 4766 said: whether an assumed `Scope` is "insufficient", and whether a scope
"cannot describe" the table.

## Consequences

8.2.5.26-t05-fail-a (rule 1) and -t06-fail-a (rules 1, 2, 3) leave the 37 veraPDF alone failed.
**8.2.5.26-t05-pass-e is refused where veraPDF passes it**: its row header states
`/Headers [(Index)]` and no element states that `ID`. Table 384's sentence is plain and is kept;
veraPDF's rule for the test reads only whether every cell states `Headers`.
