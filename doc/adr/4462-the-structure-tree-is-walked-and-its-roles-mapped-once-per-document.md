# 4462 — The structure tree is walked, and its roles mapped, once per document

Session 2524. Status: **accepted**. Context: review 2497's D08 (its time) and D09, review 2498's
R07, ISO 32000-2 §14.7.3 and §14.8.2, ADR 2448.

**The decision.** Two memos in `Document::derived`, both functions of the bytes, since `Tree::of`
is the only tree a document has:

- `Tree::with_walk` keeps `Tree::walk`'s answer with its content items' positions by `/Pg`;
  `logical_order` merges one page's positions with the unpaged ones in walk order, and
  `logical_range` reads the same walk. Every page-scoped question and every Tab press walked the
  whole tree before.
- `Tree::walk_role_map` keeps each walk's end by the element's `/S` and its `/NS` reference, and
  resolves the root's `/RoleMap` once. An element whose `/NS` is written inline has no identity
  to key by and is walked as before.

**Why.** A 64-step chain through a large role map, resolved at every step for every element of a
page change, and a 2^20-item walk per page asked, were each the same answer recomputed.

**Costs.** The walk held for the document's life — it was built in full per question already —
and one end per type. The inherited-attribute climbs up `/P` and the per-step copy of a
namespace's map stay; the copies are round 2518's R04.
