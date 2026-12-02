# 4245 — A two-page spread is kept, and read ahead, whole

Session 2452. Status: **implemented** in `viewer-core`. Context: ADR 4228 (two pages kept per
document, charged against the memo's budget), whose last consequence named the gap: "Under Table
29's two-page arrangements one page is kept behind ... a turn back brings two pages, and one of them
is read again"; ADR 2360 (a two-page turn's read).

## Decision

**What is kept is a spread on each side**: `open::kept::Kept` holds the pages the arrangement let
go of last — as many of the last of them in page order as a row of the arrangement holds
(`layout::columns`) — and the pages of the next spread read ahead (`layout::pages_in` of the row
after the screen's last page). Under every one-page arrangement that is one page each, as before.

- `Viewer::read_ahead` hands out the first page of the next spread not already kept, so a host
  asks again once a read is in and gets the second; `quorra` and the toolkit windows start the next
  read as soon as one is kept, rather than waiting for the next frame.
- **The same memo charge**: the spread left is kept as far as it fits the memo's budget alone, and
  the pages read ahead only into what it leaves; a lowered budget lets go of the pages read ahead
  first, the last read first, then the pages left. A page read ahead of another spread is let go
  when one of the next spread is kept.

## Consequences

- `tests/read_ahead.rs::a_spread_reads_both_pages_of_the_next_spread_ahead` (both pages read, and
  the turn onto them interprets nothing) and
  `a_turn_back_onto_a_spread_finds_both_pages_just_left` fail on the one-page `Kept`.
- At most the memo's budget is held, as before: a spread is not charged more than its pages.
