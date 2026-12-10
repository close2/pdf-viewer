# 6262 — The linearizer's page walks are charged for what the pages share

Session 2757. Status: **accepted** and **built**. Context: ISO 32000-2 Annex F (§F.3.7, Table
F.4); CLAUDE.md principle 3; review 2490 finding N13, review 2498 R01 (construction C2); ADRs 4395,
4396 (`Walk`), 5807 (per-page closures are Table F.4's own list). Code:
`crates/pdf-syntax/src/linearize.rs` (`place`, `PAGE_WALK_REENTRIES`,
`LinearizeError::PageWalksPastAllowance`). Test: `pdf-syntax`
`linearize::tests::page_walks_that_share_a_closure_are_charged_for_each_page_after_the_first`.

## Context

Every walk the linearizer makes over its own index graph keeps an entered-set already: `Seen`'s
stamps for §F.3.7's page walks and `preorder`, a flag vector for `reachable` and
`reached_without_thumbnails`, a set for the outline and the beads. What nothing bounded is the
page walks *together*: each page's walk starts a new stamp, so an object `p` pages share is
entered `p` times, and `p` pages sharing a closure of `s` objects cost `p × s` in time and in the
closures `Placement` keeps. ADR 5807 argued the repetition is Table F.4's — each page's hint entry
lists a shared object identifier for every shared object the page references — so it is the
hint table's own size and cannot be memoised away. Plant on this base: three pages sharing five
objects re-entered them ten times and a figure of nine refused nothing.

## Decision

1. **An allowance on the re-entries, refused by name.** `place` counts, page by page, the objects
   a page's walk entered that an earlier page's walk had entered, and refuses the whole output
   with `LinearizeError::PageWalksPastAllowance` past `PAGE_WALK_REENTRIES`, 2^22. First entries
   are not charged: they are at most the object count, which the assembly already holds.
2. **Charged after each page's walk, not inside it.** One walk enters each object at most once, so
   the overshoot is at most one walk, bounded by the object count; a charge inside `descend` would
   thread a counter through a function that already takes eight arguments, for no tighter bound.
3. **Refused, not cut.** A hint table that listed some pages' shared objects would misplace the
   rest, and `allowance.rs` (ADR 4394) names this case: "refusing the unit whole where a partial one would be wrong". No
   bound class: a `BoundClass` is a reading's cut on the document's channel, which a validator
   reads, and the linearizer writes.
4. **Not ported to `Walk`.** `Walk` keys on `ObjectId`, records its cut on a `Document`, and runs
   its body on the native stack with a depth cut. The linearizer walks indices into an assembly
   that has no `Document`, iteratively so a long chain cannot overflow the stack, and it must place
   every object, so a depth cut would be a refusal of a valid file. What the review's C2 asks of a
   walk — an entered-set and an allowance charged for entries — each page walk had in the first
   and now has in the second.

## The figure

2^22 is a choice, not a derivation. A closure keeps an entry in sixteen bytes and the hint table a
reference in as many again, so the figure holds the writer's added memory under 128 MiB, and it
admits four thousand pages each sharing a thousand objects — past what a real document's pages
share. A larger valid document is refused by name, and the figure is the owner's to raise.
