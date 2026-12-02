# 2478 — The display list's unread half audited

2026-12-02, worktree `pdf-viewer-audit`, on main at `ea810b16a`. A read-only audit of the
`pdf-render` modules that review 2477 left unread. Shadings were checked against §8.7.4.5 and
Table 77, tilings against §8.7.3.1 and Table 74, and the scan-conversion helpers against §10.7.4
and §10.7.5. The audit also covered the backend contract, selection and crop, and the costs a page
can drive.

Review: `doc/reviews/2478-display-lists-unread-half-audit.md`, with its findings in
`doc/reviews/2478-display-lists-unread-half-audit/findings.json` (`2478-E01` to `E08`: 3 medium,
5 low).

- **E01.** A folded tiling mark loses the cell box clip. Where `/BBox` is narrower than the step,
  it paints into the gap between cells.
- **E02.** A mesh shading's paint costs triangles times area. Only the triangle count is bounded,
  and `backend.rs`'s "O(target area)" does not hold for it.
- **E03.** `clip_region` is quadratic in a clipping path's subpaths, with no cap, on every
  backend.
- **E04 to E08.** Ramp samples are shared by interval count rather than width. The budget cap
  breaks a patch lattice's alignment silently. render-gpu never asks `paints_nothing`. The
  `MAX_EXTENT` sub-pixel claim fails from 2^23. The strip planner's band index can outgrow its
  list.

What held is listed in the review. It covers the blend circles, the axial projection, the type 1
domain, the parametric meshes, the patch precedence and bounds, `/Background` and `/AntiAlias`,
the tiling snap and copies, and the four-component non-separable rule. About 7,500 of 13,000
non-test lines were read directly. No subagent was used. `geom.rs` and most of the
scan-conversion helpers were not read whole.

Nothing was fixed. No owner question was asked.

Ledger: no row moves; no code changed.

**Gates.** None ran. The brief forbids every `cargo` command in this round, and the round changed
no code: it added one review, its findings file and this record. No gate ran (0 of 0).
