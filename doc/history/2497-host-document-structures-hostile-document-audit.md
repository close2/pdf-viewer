# 2497 — The document structures the host reads audited for what a hostile document can make them do

2026-12-03, worked in the worktree `pdf-viewer-audit`, on main at `334dcfc66`. A read-only audit
of the structures the viewer process reads beyond page one's content: the page tree, page labels,
named pages, outlines and destinations, action `/Next` chains, article threads, the structure tree
behind accessibility, tab order and logical text, and `viewer-core`'s find. It was read against
CLAUDE.md principles 3 and 2 and ISO 32000-2 §7.7.3, §7.9, §12.3, §12.4.3, §12.6 and §14.7.

Review: `doc/reviews/2497-host-document-structures-hostile-document-audit.md`. Its findings are in
`doc/reviews/2497-host-document-structures-hostile-document-audit/findings.json` (`2497-D01` to
`D11`: 6 high, 4 medium, 1 low). The high ones:

- a structure destination's page is found by a walk with no visited set, 16^8 visits from the
  catalog's `/OpenAction`, before page one;
- the structure walk deep-copies every child before its seen test, on every page change;
- `Pages` is rebuilt per question, so a tree that leads nowhere costs a whole-file scan per page;
- a recovered page's `/Parent` loop has no cycle test and copies the page 2048 times;
- name and number trees expand a shared leaf array once per leaf, at open for page labels;
- outline and thread titles are counted and never measured.

What holds: the page tree's depth, visit and path bounds, outline, action-chain and bead bounds,
name-tree lookups, and find's one page per step.

Two Sonnet passes: a census of prior findings, and a census of walks, input-sized allocations and
nested loops. Each was calibrated, and both answers were correct. Their leads were re-read before
filing. The prior findings the review lists were not re-filed.

No question was filed. No ledger row moved.

**Gates.** None ran. The brief makes this round read-only with no `cargo` command of any kind, and
it changed no code. No gate ran (0 of 0).
