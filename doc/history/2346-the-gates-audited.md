# 2346 — The gates, audited

A read-only round on main at `1acbe1ef0` that built nothing, worked in the worktree
`pdf-viewer-audit6`. It audited the gates principle 2 names and the conformance crate's gates:
what each measures, by how many samples, under which ceiling, and whether it can fail. The review
is `doc/reviews/2346-gates-audit.md`, and its findings are in
`doc/reviews/2346-gates-audit/findings.json`: 15 findings, 5 high, 4 medium and 6 low.

- **Q01.** `peak_anon_mib` is judged beyond a device median that moves between runs as a block,
  so three rows failed at once on 2026-11-27 with their first pages unchanged.
- **Q02.** The load ceiling counts 48 cores on a VM where this user's processes have 32 CPUs.
- **Q03, Q04.** A turn run that judged none of its 33 figures passed. The train's one exit code
  was red on all of its last 25 runs.
- **Q05.** Two `fixed-documents.toml` rows are overwritten by the rows after them.
- **Q06, Q07.** The clock rule bands bimodal sets, and the clocks run at nice 19.
- **Q08 to Q15.** Conformance gates that test a name or a count, and two environment switches.

Reviews 2307 to 2343 and 2038 were checked for overlap. Review 2309's P01 is built (A1130) and is
not filed again. No owner question was needed.

**Gates.** The brief made this round read-only, with no `cargo` command of any kind, because disk
is the machine's limit and the lane has no build directory. The round changed documentation only.
No gate ran (0 of 0).
