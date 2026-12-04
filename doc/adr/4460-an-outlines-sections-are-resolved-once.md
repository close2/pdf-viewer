# 4460 — An outline's sections are resolved once

Session 2524. Status: **accepted**. Context: review 2497's D11 (its time; the copy of `/Dests` per
lookup is review 2498's R04), ADRs 0890, 1543.

**The decision.** `Outline::sections` resolves every item's destination once against a page index
into `Sections`, the title of the last item in reading order naming each page; `Sections::at`
answers `section_at_with`'s question by a range lookup. `viewer-core` keeps one in `Open` beside
the outline and the page index, filled by `Preparation::run` off the drawing thread or on first
use, so a page turn names its section without resolving the outline again.

**Why the same answer.** `section_at_with` keeps the item with the greatest page at or before the
turn, a later item winning a tie; the map keeps the later item per page and the lookup takes the
greatest page, which is the same item.

**Costs.** One title per page an item names, held for the document's life.
