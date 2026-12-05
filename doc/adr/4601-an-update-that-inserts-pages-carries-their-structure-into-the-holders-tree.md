# 4601 — An update that inserts pages carries their structure into the holder's tree

Session 2546. Status: **accepted**, built. Context: `doc/todo/81` section 4 step 3; record 2543's
left finding 1; review 2505-P06; ADRs 4346, 4357, 4581; ISO 32000-2 §7.5.6, §14.7.1, §14.7.5.4,
Table 354, Table 355, Table L.2; ISO 14289-1 section 7.4.4; ISO 14289-2 section 8.2.5.2.

## Context

`update InsertPages` and `ReplacePage` stripped every carried page's `/StructParents` and left the
incoming tree behind, so the carried content was outside the holder's tree and every PDF/UA input
lost its claim: 233 each over the corpus walk (record 2543). A merge carries both trees (ADR
4357); an update writes into the file the person has open and appends what changed (§7.5.6), so
it cannot rebuild the holder's tree the way a merge builds a new one.

## Decision

1. **The holder's tree stays where its producer wrote it, and the incoming tree joins it**
   (`crates/pdf-transform/src/update/structure.rs`). The incoming elements are carried as new
   objects with the pages; the incoming root stands for the attachment point, so every carried
   top-level `/P` names it. The attachment point is the holder's one top-level element where it
   is a `Document`, else the root, so part 2's single `Document` stays single (Table L.2 lists
   `Document` among a `Document`'s children).
2. **Keys move by one offset.** Every carried `/StructParents` and `/StructParent` is moved past
   the holder's largest key (or `/ParentTreeNextKey`, whichever is greater), and the parent tree
   is written again as one flat `/Nums` holding the holder's entries and the carried ones. Each
   page's array crosses at its own length and order, so no content stream changes.
3. **What a merge reconciles, an update declines.** An `/IDTree` identifier, a `/ClassMap` class
   or a `/RoleMap` type both documents state differently would need the holder's elements
   rewritten or renamed; the update rewrites none, so the pages then arrive untagged as before,
   the reason is a warning, and the claim goes with `PagesCarriedUntagged`. Namespaces of the
   same `/NS` (and no `/RoleMapNS`) are one namespace; others are appended to `/Namespaces`.
4. **Where the carried elements go in the order is a choice**: before the first child of the
   attachment point whose content starts on a page at or after the insertion point. The standard
   says nothing about it; the page order is the only order the person stated.
5. **The claim is settled as a merge settles it**: kept where the incoming document makes the
   same claim and the two are not one strongly and one weakly structured; a part 1 claim kept is
   asked section 7.4.2's numbered sequence once more of the written file (ADR 4577).
6. An incoming catalog `/Lang` that is not the holder's is written on each carried top-level
   element stating none (ADR 4357 section 4).

## Cost

The holder's old parent tree nodes stay in the file unreferenced, under the update. A flat
`/Nums` of a large document is one large array, which §7.9.7 permits. A collision declines the
whole carry rather than one element: the update cannot answer for an element it cannot rename.

## Tests

`crates/pdf-transform/tests/pdf_ua_claim.rs`:
`inserted_pages_carry_their_structure_and_keep_the_claim` (failed before: no claim kept).
