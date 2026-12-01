# 4228 — A page kept off the screen, and what a speculation may take from the memo

Session 2448. Status: **implemented**. Context: `doc/questions/A1203` (the owner's Option 1 of
Q1203); ADR 3999 (the document memo, and its first consequence for this round); ADR 4171 (the
memo's budget is the host's); ADR 0256 (the owner's word on memory kept for speed); ADR 4227 (the
read ahead this keeps).

## Context

Q1203's Option 1, which the owner took, has two halves beside the read ahead: "Keep the result
within the display-list memory the arrangement already allows. Keep the page just left as well, so
that a turn back is free." Until now an interpretation lived exactly as long as its page was on
the screen (`Viewer::arrange` dropped it), so a turn back interpreted again, with only the memo's
rasters and profiles to shorten it. ADR 3999 named the hazard a speculation brings: it fills the
memo and, least recently used first, can evict what a turn back would hit.

## Decision

**Two pages are kept per open document, and no others** (`viewer_core::open::kept::Kept`): the page
the arrangement let go of last, and the page read ahead. A page arriving on the screen is taken
from there before anything interprets it (`Viewer::bring_back_kept`): the page read ahead through
`Viewer::install`, exactly as a read made then would be installed, its reports said then; the page
left as it stood, its own reports said again as a page read again says them, the document's
sentences said once (`Interpreted::own_reports`).

**What keeps one current is what keeps a page on the screen current.** A kept page carries the ink
and the magnification it was read under. `Open::stale` — an edit, a layer, a field, the widget
policy, the simulation — empties both; a page §12.5.3's `NoZoom` makes depend on the magnification
is used only at the magnification it was read at, `Open::reinterpret`'s rule.

**They are charged against the memo's budget, the page left first.** Each is charged what its
interpretation charged its list and readback (`Interpretation::list_bytes`) against the figure the
host set for the memo (`Command::MemoBudget`, `--document-memo`, default 64 MiB). The page left is
kept where it fits the budget alone; the page read ahead only where it fits beside it, and it is the
one let go when a lowered budget no longer holds both. "The display-list memory the arrangement
already allows" read literally is `MAX_LIST_BYTES`, 2 GiB a page, and two more of those is past the
owner's "1 GB is definitely too much"; the memo's budget is the one figure a host already states for
memory kept across pages, so a host that turns the memo off turns these off with it. A turn back
onto a page whose list passed the budget interprets it, as before.

**A speculation takes nothing from the memo the reader's pages hold**
(`pdf_model::progress::Speculation`, `DocumentMemo::admit`, `Held::touch`). Under one, a lookup
marks nothing as used, and a kept entry goes only into room the budget already has, marked oldest,
so that it is the first evicted. The first rule matters as much as the second: a read ahead that
only *finds* page N-1's images would otherwise make them newer than page N's, and the next page
the reader decodes would evict page N's instead.

## Consequences

- A turn back onto the page just left interprets nothing and draws the very list it drew
  (`tests/read_ahead.rs::a_turn_back_finds_the_page_just_left`); the launch gate prints it
  (ADR 4229).
- At most the memo's budget more is resident per document, and nothing at all under a budget of
  zero (`a_memo_budget_of_zero_reads_nothing_ahead_and_keeps_nothing`).
- `pdf-model`'s `content_suite` holds both memo rules (`read_ahead::a_read_ahead_evicts_nothing_the_reader_s_page_kept`
  and `read_ahead::a_read_ahead_reorders_nothing_it_finds`), and each fails with the rule planted
  back (`speculating` answering false).
- Under Table 29's two-page arrangements one page is kept behind, the last of those let go in page
  order; a turn back brings two pages, and one of them is read again.
