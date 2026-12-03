# 2488 — The tests added since the last audits audited for their evidence

2026-12-03, worktree `pdf-viewer-audit`, on main at `8e95d7424`. This was a read-only audit of the
test code that `a9e3fe024..HEAD` added or changed, about 15 000 lines in 122 files. It asked
`CLAUDE.md` principle 5's and principle 1's questions: where each expected value comes from,
whether each test can fail, whether any passes by skipping, and whether any is flaky by
construction.

Review: `doc/reviews/2488-test-evidence-since-the-last-audits-audit.md`. Its findings are in
`doc/reviews/2488-test-evidence-since-the-last-audits-audit/findings.json` (`2488-X01` to `X08`:
1 medium, 7 low). The census tables are beside the findings.

- **X01.** confined-transport's gate test is ordered only by two sleeps. It can hang `join`, or
  fail on a wake before the closure's store.
- **X02, X03.** A kill-in-flight race against the disk, and a rayon stacking control that
  nothing forces.
- **X04.** Five new sites where a test skips and still passes (2311-T06's family).
- **X05.** A 14 400-unit limit attributed to ISO 32000-2 §14.11.2.1, which is ISO 32000-1
  Annex C, and computed as 200 inches where the test's page is 2000.
- **X06, X08.** A reproducer that passes on any error, and an `Indeterminate` the comment does
  not derive.
- **X07.** Five choices pinned without being named as choices.

No expected value in the window was taken from another implementation's output. The
OpenSSL-made fixtures are inputs, not expected values; the one exception is 2468-S10, already
filed. Five Sonnet subagents took the census (371 rows). I read every flagged row at source, and
one or more new tests in each of five of a seeded random ten files.

Nothing was fixed. No owner question was asked.

Ledger: no row moves; no code changed.

**Gates.** None ran. The brief forbids every `cargo` command in this round, and the round changed
no code. It added one review, its findings file, its census tables and this record. No gate ran
(0 of 0).
