# 2398 — The teaching walks re-audited after the fixes

A read-only round on main at `8f01d8ddd`. I worked in the worktree `pdf-viewer-audit6`. It built
nothing and fixed nothing. It re-followed the six walks under `doc/teaching/` against the code a
day after review 2321. The review is `doc/reviews/2398-teaching-walks-reaudit.md`, and its findings are
in `doc/reviews/2398-teaching-walks-reaudit/findings.json`: 30 findings, 4 high, 10 medium and 16 low.

- **2321 status.** W04, W06 and W56 are closed, by the signature walk's rewrite. W14, W19, W53
  and W57 are worse. The other 52 are open, including four of 2321's five highs. No commit touched
  the teaching gate.
- **The four new highs teach the opposite of the code.** In the form walk, the saved appearance
  is now a new object (T01, ADR 3953), and read-only is the reader's level (T02, ADR 4007). Both
  changed on 2026-11-29, and neither commit opened the walk. In the signature walk, the policy tree
  and name constraints are "omitted" (T03, ADR 2724), and the trust conditions are "not evaluated"
  (T04, ADR 2714). The rewrite that claimed to follow the code kept both sentences.
- **No walk ends where a student can run its example (T14).** Each walk's one command is the
  teaching gate.

Six Sonnet passes, one per walk. The round re-read every high finding and most mediums in the code.
No owner question was needed.

**Gates.** None ran. The brief made this round read-only, with no `cargo` command of any kind,
because disk is the machine's limit and the lane has no build directory. The round changed
documentation only. No gate ran (0 of 0).
