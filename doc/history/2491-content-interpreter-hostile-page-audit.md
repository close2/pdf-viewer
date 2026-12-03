# 2491 — The content interpreter audited for what a hostile page can make it do

2026-12-03, worked in the worktree `pdf-viewer-audit`, on main at `ae9ed96fa`. A read-only audit of
`pdf-model`'s content interpreter (`content.rs`, `content/`, `resource_walk.rs`, `page.rs`,
`optional_content.rs`) against CLAUDE.md principle 3, inside ADR 1809's ruling that time is the
person's to stop and memory is bounded by `MAX_LIST_BYTES`.

Review: `doc/reviews/2491-content-interpreter-hostile-page-audit.md`. Its findings are in
`doc/reviews/2491-content-interpreter-hostile-page-audit/findings.json` (`2491-Q01` to `Q12`: 6
high, 4 medium, 2 low). The high ones:

- one show operator draws any number of glyphs between two asks of the list budget;
- a path under construction and a text object's clip are uncharged until painted or ended;
- commands wrapped into a group or soft mask between two checks are never charged;
- distinct decoded image rasters are held by the list and not charged;
- `/Order` is expanded through a self-referencing array at open, in the host (4^16 nodes from two
  objects);
- the `/VE` gather walk makes 2^32 calls on a one-object cycle, in the host's layer panel.

The nesting bound across every kind of stream, the Type 3 re-entry refusal, the tiling copies'
charge, the `q` and operand counts, and the resource and page-tree walks were checked and hold.

Three Sonnet passes went over the crate: a census of prior findings, then recursion and budgets,
then allocations and loops. Findings that rest on a census line and were not re-read say so.
2307-S04, 2317-C01, 2391-Y01, 2327-H09, 2344-I10, 2388-Y08 and 2333-K03 were not re-filed.

One question was filed: Q1715, on how resident image rasters join the memory bound. No ledger
row moved.

**Gates.** None ran. The brief makes this round read-only with no `cargo` command of any kind, and
it changed no code. No gate ran (0 of 0).
