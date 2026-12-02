# 2477 — The display list and its shared geometry audited

2026-12-02, worktree `pdf-viewer-audit`, on main at `c0575b06e`. A read-only audit of `pdf-render`
as the one description both lanes draw from, and as a lesson. It checked the geometry rules
against §8.4 and §10.7, separations and transfers against §10.5, §10.8.3 and §11.7.5, the
allocations a page can drive, the crate's one responsibility, and the optimisations' figures.

Review: `doc/reviews/2477-display-list-and-shared-geometry-audit.md`, with its findings in
`doc/reviews/2477-display-list-and-shared-geometry-audit/findings.json` (`2477-D01` to `D07`: 3
medium, 4 low).

- **D01.** A mitre is lost where a zero-length segment reaches its vertex. Both join walks share
  the blind spot.
- **D02.** A positive dash of 0.002 path units or less is drawn as a zero dash's dot. The test is
  in the path's space, and a corpus count is its safety argument.
- **D03.** The end-of-rule dot and the dashed close decide "exactly" by f32 equality, and
  `[0 1.2]` on 3.6 misses. `closing.rs` uses `f32::hypot` for an exact comparison.
- **D04 to D07.** A coverage called exact that double-counts caps, four quotations that are not
  verbatim, optimisations without figures, and corpus counts written as prose.

What held is listed in the review. The crate reads no document. The mitre ratio, the closing
words, both of §10.7.5's requirements, the transfer choice and the separation steps match their
clauses, and every page-driven allocation found has a bound. About 4,000 of the crate's lines were
read directly. Three Sonnet subagents took the quotation, allocation and optimisation censuses.
`shading.rs`, `strips.rs`, `sub_pixel.rs`, `thin_segment.rs` and `collapsed.rs` were not read
whole.

Nothing was fixed. No owner question was asked.

Ledger: no row moves; no code changed.

**Gates.** None ran. The brief forbids every `cargo` command in this round, and the round changed
no code: it added one review, its findings file and this record. No gate ran (0 of 0).
