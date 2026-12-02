# 2474 — The gates, tools and smaller crates audited since the last audits

2026-12-02, worktree `pdf-viewer-audit`, on main at `486197438`. This was a read-only audit of what
changed in `tools/`, `pdf-colour`, `pdf-archive`, `pdf-fuse`, `fuzz/` and `hosts/windows` since
`a9e3fe024`, outside fixtures. It read each changed gate as a round that must trust it would:
whether it can pass on a regression, whether a recalibration keeps a regression red, and whether
its population escapes a move.

Review: `doc/reviews/2474-gates-tools-and-smaller-crates-since-the-last-audits-audit.md`, with
findings `2474-G01` to `G09` (0 high, 3 medium, 6 low).

- **G01, G02.** A bands retake drops the hand-taken clock-level split from the machine's own file,
  and it re-bands a regression with no comparison to the band it read.
- **G03.** The survey's leading revisit costs N x M on a page that alternates leadings over a
  form that invokes another many times.
- **G04 to G09.** Latent exits from three sweeps; the drive's pin is environment only; Windows
  imports with no caller (2396-I01 still stands); the revocation fuzz target's indirect exemption.

Already-filed findings (2364-D03, 2346-Q06, Q07, 2315-E02, 2472-T02, 2396-I01 to I07) were not
filed again.

Nothing was fixed. No owner question was asked.

Ledger: no row moves; no code changed.

**Gates.** None ran. The brief forbids every `cargo` command in this round, and the round changed
no code: it added one review, its findings file and this record. No gate ran (0 of 0).
