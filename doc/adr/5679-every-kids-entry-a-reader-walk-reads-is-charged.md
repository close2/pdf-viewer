# 5679 — Every `/Kids` entry a page-tree walk reads is charged

Session 2684. Status: **accepted**. Context: review 2500 W12's shape on the reader's side; ADR 5646;
ADR 1496 (the walk's budget); ISO 32000-2 §7.7.3.2.

## Context

ADR 5646 left open whether `pdf_model`'s `count_leaves` pays `k × m` on W12's shape. The premise
holds, and for all seven of the reader's page-tree walks (`collect_named`, `locate`, `collect`,
`count_leaves`, `reaches_a_page`, `find_leaf` and the exact count): each charged `Walk::visited`
only after a node read as a dictionary, so an entry naming no object, an entry that is no
reference and an entry closing a cycle each cost a lookup and no budget. A root naming one node
`k` times, whose `/Kids` names `m` objects the file does not hold, cost `k × m` against a budget
that moved `k`. `update::leaves_under`, which ADR 5646 holds to the reader's reading, skipped an
entry that is no reference the same way.

## Decision

A walk charges a node when it enters it, before reading it, and charges an entry it does not walk
into — no node, or a node above it — where it skips it. Every entry costs one; a well-formed tree,
whose every entry is a node met once, is charged exactly what it was. `update::leaves_under`
charges an entry that is no reference likewise, so the two still bound one tree alike.

## Consequences

`hostile_budgets::a_node_named_many_times_whose_kids_name_nothing_reaches_the_budget` (1100 × 1100
dangling entries reach `MAX_NODES_VISITED` and say so; it fails on the old walks), and
`update::tests::every_entry_the_count_reads_is_counted` gains two integer entries (19 counted).
