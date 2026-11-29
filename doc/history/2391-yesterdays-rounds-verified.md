# 2391 — Yesterday's rounds verified

A read-only audit of main at `7c762306c`, worked in the worktree `pdf-viewer-audit3`. It built
nothing and fixed nothing. It verified rounds 2289 to 2306 and 2310 against what each claims: the
owner answer, `doc/todo` row, ledger row or review finding it built. The review is
`doc/reviews/2391-fix-verification-yesterday-audit.md`, and the findings are in
`doc/reviews/2391-fix-verification-yesterday-audit/findings.json`: 20 findings, 0 high, 9 medium
and 11 low.

- **Hold:** 2289, 2292, 2294, 2296, 2299, 2300 and 2301. 2298, 2302 and 2303 hold apart from low
  findings.
- **Does not close what it claims:** 2310's 2307-S04 (Y01: a barren reading is charged by operators,
  so a whitespace-heavy form is lexed ~2^19 times); 2305's §12.10.4 closure (Y02: six methods the
  held Guidance Note documents are refused); 2297's snapshot (Y03: never visible for an opaque
  embedded video).
- **Regression:** 2306 (Y04: ancestors keep `/ActualText` in the nothing-to-split case).
- **Other mediums:** Y05 page resources take a form's shading replacement; Y06 two rich media ledger
  notes contradict the code; Y07 `/Toolbar` read for video against §13.7.2.2.5; Y08 a refused
  PO/PV activation says nothing; Y09 XFA's launch plan weighs no memory.

Six fresh subagents each read one thread of rounds; four of their medium findings were reread
against the code at HEAD before filing. One owner question was written, Q1388 (does a rich media
video show a controller bar).

**Gates.** The brief made this round read-only, with no `cargo` command of any kind, because disk
is the machine's limit and the lane has no build directory. The round changed documentation only.
No gate ran (0 of 0).
