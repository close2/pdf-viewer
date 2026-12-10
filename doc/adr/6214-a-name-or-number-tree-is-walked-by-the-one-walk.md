# 6214 — A name or number tree is walked by the one walk

Session 2751. Status: **accepted** and **built**. Context: ISO 32000-2 §7.9.6, §7.9.7; CLAUDE.md
principle 3; review 2498 R01 (construction C2), review 2497 D05; ADRs 4395, 4396 (`Walk`), 5689 (the
tree's pair and key bounds). Code: `crates/pdf-syntax/src/tree.rs` (`objects`, `descend`,
`collect`, `TREE_OBJECTS`, `TREE_DEPTH`). Test: `pdf-syntax`
`tree::tests::nodes_that_share_one_kids_array_read_it_once`.

## Context

`tree.rs` kept a hand-made record of the `/Kids` nodes and pairs arrays it had entered, by object
number, and a depth checked by hand. D05's pairs half was fixed under ADR 5689, but the record left
the `/Kids` array itself out: `n` nodes each naming one array of `n` kids by reference read the whole
array `n` times, `n²` steps from `2n` small objects. Plant on this base: 1 024 nodes, 1 024 reads of
the shared array where one is owed, in both the whole-tree walk and `lookup`. A depth past
`MAX_DEPTH` was dropped without a word.

## Decision

1. **Both walks run on `pdf_syntax::walk::Walk` in `Mode::Once`**: each node, each `/Kids` array
   and each pairs array is entered once and charged on entry, under `TREE_OBJECTS` at
   `WALK_ENTRIES` (2^20, ADR 4396's figure). §7.9.6 makes the structure a tree, so an object named
   twice holds its keys once, and its second naming adds nothing a reader can use.
2. **The depth is the walk's `Depth`**, `TREE_DEPTH` at `2 × MAX_DEPTH + 1` entries (a level is a
   node and its `/Kids` array). Past it the walk is cut and the whole-tree walks name the cut in
   `Collected::cut`, which their callers record; it was a silent stop.
3. `lookup` answers a key past either bound as absent, as it answered one past the depth. It has no
   document to record on; the callers that need the cut use the whole-tree walks.

## Consequences

- Review 2498's R01 sites: B03 is on `Walk` already (ADR 5749); L06's colourant entries are parsed
  once a name and without the simulation (ADR 5811), so no level fans out by more than one and the
  depth bound is the bound; N13 is a walk over the linearizer's own index graph, kept as its site by
  the review itself, and stays open.
