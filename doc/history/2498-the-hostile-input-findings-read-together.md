# 2498 — The hostile-input findings read together, and the constructions that retire them

2026-12-03, worked in the worktree `pdf-viewer-audit`, on main at `db05fd373`. A read-only review
of reviews 2490 to 2497 (85 findings, 38 high), which asked which shapes recur and where one
construction makes a shape impossible rather than patched. It was read against CLAUDE.md
principles 1 to 4 and ADRs 1809, 2448, 2588 and 3477.

Review: `doc/reviews/2498-hostile-input-findings-read-together-review.md`. Its entries are in
`doc/reviews/2498-hostile-input-findings-read-together-review/findings.json`: `2498-R01` to `R11`
are shapes, and each lists the findings it covers, so the eleven account for all 85. `R12` to `R15`
are what no single audit could see:

- the host's reads have neither a stop nor a bound;
- the worker's 4 GiB is promised to more than one budget;
- the glyph charge has to be in outline bytes;
- the walk and the budget are reinvented per site.

Nine constructions are proposed, with an owner crate and a page-one cost for each:

- shared values from the document;
- one reference walk;
- charge where made;
- one resident account per confined interpretation;
- a typed cut on the repair channel;
- one allowance type scoped per unit;
- reading under the length the reader can use;
- one hostile-shape harness;
- one evaluation price.

The brief's example of one per-document allowance threaded through every layer is argued against.
Seven fix groups are given in order, from the harness and the crash class first.

Four questions were filed: Q1743 (ADR 1809 in the host), Q1744 (ADR 2448 and the field tree's
walk), Q1745 (Q1715 and Q1719 answered as one account) and Q1746 (cuts on ADR 3477's channel). No
ledger row moved.

**Gates.** None ran. The brief makes this round read-only with no `cargo` command of any kind, and
it changed no code. No gate ran (0 of 0).
