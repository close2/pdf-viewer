# 4681 — A table whose page goes goes whole, and a table a page cuts takes the claim

Session 2556. Status: **accepted**, built. Context: ADRs 4346, 4602, 4651; record 2552; ISO 32000-2
§14.7.1, §14.8.5.7 and Table 384; ISO 32000-1:2008 Tables 337 and 349; ISO 14289-1 sections 7.1 and
7.5; ISO 14289-2 section 8.2.5.26.

## Context

With ADR 4651's grid reading, `update ReplacePage` kept the claim on two outputs the check refuses,
both `SpanPastTable`: veraPDF's 7.2-t15-pass-a and 8.2.5.26-t01-pass-a. Each is one page holding one
table whose first row has an **empty** `TD` with `/RowSpan 2` — no `/K`, no `/Pg`. ADR 4602's walk
takes out every item drawn on the page and an element "left holding nothing"; the empty cell held
nothing to take, so it stayed, its row stayed for it, and the table stayed as one row with a cell
spanning two. `DeletePage` walks the same code and has the same shape; `InsertPages` takes nothing out.

A table can also span pages. A page taken out that holds some of its rows leaves the rest, and a
row span can then reach a row that went, or a row that stays loses the cell an earlier row's span
gave it. Table 384 makes `/RowSpan` "The number of rows in the enclosing table that shall be spanned
by the cell"; part 2 section 8.2.5.26 says "Tables shall be regular."

## Decision

1. **The elegant remedy, where the table went whole.** An element the walk changed that is left
   holding **no content** — no marked-content identifier, no content item, no element holding one
   — goes, the empty elements under it with it. §14.7.1 keeps structure "with pointers from each to
   the other"; an element whose every pointer named the page that went describes nothing left, and
   an empty cell's only meaning is its place among the cells that went. An element the walk did not
   change keeps its emptiness, which is its producer's; one stating an `/ID` stays without `/K`
   (ADR 4371). An element met twice is counted as holding content, so nothing goes on a reading the
   walk did not finish.
2. **The named loss, where a table was cut.** The writer does not rewrite a cell's `/RowSpan` to the
   rows that stayed, nor add a cell where a span left a hole: either would state a table the
   producer did not, and the second would put in structure no producer wrote. So the update asks
   the written file's grids (`pdfua::table_breaches`, the reading ADR 4651 built), for both parts,
   and where they breach in a way the source's did not, the claim goes as `Unshown::TableCut`
   (ADR 4346: no writer keeps a claim it did not show it kept). A breach the source already had is
   the source's.

## Consequences

- The two corpus outputs keep their claim and meet the part; a table cut by a deleted or replaced
  page loses the claim with the loss named. Every update that keeps a claim now opens its output
  once more for both parts (it did for part 1's headings); the update is not on a launch path.
- `Unshown` gains `TableCut` and `pdf_model::pdfua` gains `table_breaches`; `fuzz/` is checked.
- Tests: `a_table_whose_page_goes_leaves_no_cell_behind` and
  `a_table_cut_by_a_deleted_page_takes_the_claim` in `pdf_ua_claim.rs`, each over both parts,
  both failing before the change.
