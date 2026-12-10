# 5847 — `Pages::every` answers the walk's leaves and sizes nothing from `/Count`

Session 2705. Status: **accepted** and **built**. Supersedes ADR 1953's point that a tree whose
`/Count` disagrees with its pages is answered by one lookup per index. Context: ISO 32000-2 §7.7.3.2
Table 30, CLAUDE.md principle 3; review 2497 finding D10, review 2498's R03.
Code: `crates/pdf-model/src/page.rs` (`Pages::every`, `every_leaf`, `Every`).
Tests: `pdf-model` `syntax_suite` `page_tree_nodes::a_root_count_far_past_its_pages_sizes_nothing`,
`page_tree_nodes::a_false_count_beneath_the_root_is_answered_by_the_kids` (renamed from
`…_answered_by_the_lookups`, whose expectation was ADR 1953's), `page_tree_nodes::every_page_in_one_walk_is_every_page_looked_up`.

## Context

`every` padded its answer to the root's `/Count` with `resize_with` and, where any `/Count` disagreed
with the pages beneath it, fell back to `(0..count).map(get)`: a root `/Count` of 2^20 over 2^14
empty nodes and one false count cost 2^20 lookups of 2^14 nodes each, and the padding alone 2^20
`Option<Page>`s.

## Decision

1. **The walk's leaves are the answer.** Table 30 calls `/Count` redundant: "the number of pages
   descendent from a Pages dictionary can be accurately determined by examining the tree itself
   using the Kids arrays", which "definitively determines the number of descendant pages". So where
   a count disagrees, the `/Kids` order is the tree's order, and where every count agrees it is
   exactly what `get` answers index by index (`both_ways` still asserts that).
2. **Nothing is sized from `/Count`**: the answer is as long as the pages found. Every caller
   (pdf-archive's survey and tables, pdf-transform's rewrite, pdfua) reads it by `get(index)` or
   skips `None`, so an index past it reads as the page the tree does not hold, which is what the
   padding's `None` said.
3. **The lookups remain only where the walk stopped short** of pages a lookup can still reach: the
   visit bound (`MAX_NODES_VISITED`), which a lookup that skips subtrees by trusted counts reaches
   later, and a leaf whose dictionary cannot be copied out.

## Cost

On a file breaking Table 30's "shall", `every` and `get` can now place a page at different indices:
`get` still skips by the count for random access. The viewer draws by `get`; the archive and the
validator enumerate by `every`. They agree on every file that keeps the count it states.
