# 4371 — An annotation the archive removes takes its object reference, its element and its parent-tree entry

Session 2511. Status: **accepted**, built. Context: review 2505's P10; ISO 32000-2 §14.7.5.3
(Table 358), §14.7.5.4 and §7.9.7 (Table 36); ISO 14289-1 section 7.18.1; ISO 14289-2 section
8.9.2.1; ADR 1234 (the removals), ADR 2516 (the photographed page's pruning, whose walk this
follows).

## Context

ISO 19005-2 and ISO 19005-4 section 6.3 have the archive take a forbidden annotation, or one whose
flags they forbid, out of its page's `/Annots`. In a tagged document the structure element's
object reference still named it, and the parent tree's entry under its `/StructParent` still led
back to that element. The tree then described an annotation no page shows, and the walk that
copies what the output reaches carried the annotation into the file through those references.

## Decision

`archive::removed_structure` is computed once per conversion from the annotations actually removed
(the forbidden and hidden populations of the rewrites wanted) and applied as each dictionary is
written, the objects other preparations wrote included:

1. Every object reference (direct, or an `OBJR` object of its own) naming a removed annotation
   goes from the `/K` that holds it.
2. An element left holding nothing goes from its parent's `/K`, upward while a parent is left
   empty, the root excepted. An element stating an `/ID` stays without a `/K`, because the
   `/IDTree` still names it.
3. The parent tree loses the entry under each removed annotation's `/StructParent`; every node on
   the way states its `/Limits` again from the keys left (Table 36). A node left with no key keeps
   the `/Limits` it had, since it has no least or greatest key to state.
4. The walk visits each element once, is bounded by 2^20 elements and 256 levels, and refuses the
   conversion by name past either rather than writing a tree it did not finish reading.

## Consequences

- With the tree reconciled, the two removals are neutral to ISO 14289 (ADR 4369), so a PDF/UA
  document whose only loss to PDF/A is a hidden or forbidden annotation keeps its claim.
- The same pruning reaches a tagged document that claims nothing, whose tree no longer names a
  removed annotation either.
