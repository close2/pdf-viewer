# 2476 — The CPU rasterizer audited whole

2026-12-02, worktree `pdf-viewer-audit`, on main at `c894a062d`. This was a read-only audit of
`render-cpu`, about 21,000 lines of `src/`, as the correctness oracle and as the lane for frames
the device refuses. It took §11's groups, blending and soft masks, the shadings, and every
allocation and unit of work a page can drive. Clause 8's geometry was left to review 2373, which
had read it.

Review: `doc/reviews/2476-cpu-rasterizer-audit.md`, with findings in
`doc/reviews/2476-cpu-rasterizer-audit/findings.json` (`2476-C01` to `C07`: 3 medium, 4 low).

- **C01.** The CPU lane reruns a group's elements for §11.4.4's second set of variables, for a
  knockout group's group alpha and for a four-component black half. Nested groups multiply those
  runs, and `group_cost::walk` counts each group once, so `MAX_GROUP_BLIT_PIXELS` does not bound
  the lane.
- **C02.** A non-isolated knockout group's per-element whole-surface passes are uncounted by the
  same bound. 2327-H08 filed this loop's cost.
- **C03.** No budget sums the live surface-sized buffers. A 16-deep chain at the hosts'
  2^28-pixel page holds about 32 GiB, admitted.
- **C04.** `CpuRasterError::Allocation` promises a recovery that `Pixmap::new` cannot give.
- **C05 to C07.** A comment that misreads §11.5.3, one that misreads the tree, and three
  quotations that are not the standard's words.

What held is listed in the review: §11.4.4's interpolation and removal, §11.4.6's two stages,
Table 135 with the K rule, §11.3.6's compositing formula, `/Extend`, the cone, the shared rasters.

Already-filed findings (2327-H08, H11, H12, 2373-P01 to P05, 2475-R11, 2338-V02) were not filed
again. Three Sonnet subagents took the allocation, parallelism and quotation censuses.

Nothing was fixed. No owner question was asked.

Ledger: no row moves; no code changed.

**Gates.** None ran. The brief forbids every `cargo` command in this round, and the round changed
no code: it added one review, its findings file and this record. No gate ran (0 of 0).
