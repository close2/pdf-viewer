# 2495 — The colour layer audited for what a hostile profile or function can make it do

2026-12-03, worked in the worktree `pdf-viewer-audit`, on main at `0c9cbbff5`. A read-only audit
of `pdf-colour`: the ICC engine, §7.10's four function types, §8.6's colour space parsing, and the
shading and mesh readers where they evaluate functions or size an allocation. It was read against
CLAUDE.md principles 3 and 2, ISO 32000-2 §7.10, §8.6 and Annex C.

Review: `doc/reviews/2495-colour-layer-hostile-input-audit.md`. Its findings are in
`doc/reviews/2495-colour-layer-hostile-input-audit/findings.json` (`2495-L01` to `L09`: 5 high,
2 medium, 2 low). The high ones:

- a Type 5 shading's /VerticesPerRow is reserved with no upper bound, so one integer panics or
  aborts the process;
- a Type 0 function with /Size of forty 1s walks 2^40 corners per evaluation, and as a DeviceN
  tint transform it does so on the first fill;
- the function budget counts functions, not samples, so a Type 3 of 4095 references to one Type 0
  allocates about 64 GiB;
- the colour layer decodes profiles, samples and programs whole before its own bounds, and the
  4 MiB cache keeps none of it, so the same tree inflates 4095 GiB;
- a function-based shading evaluates per cell at up to 2^22 cells with no price or deadline.

What holds: the ICC tag table and LUT grid bounds, Type 0's product bound, Type 3's depth and
count, Type 4's nesting, stack and iterative evaluator, colour-space depth, and the tabulated
transfer and ramp routes.

Two Sonnet passes: a census of prior findings, and a census of input-sized allocations and
recursion in `pdf-colour` (calibrated on a planted site, which it named). L09 came from the second
pass and was re-read. 2493-Y02/Y04, 2491-Q10, 2333-K03 to K05, 2344-I01 to I11, 2327-H02/H03,
2315-E02/E03, 2184-B02 and 2308-T06 were not re-filed.

No question was filed. No ledger row moved.

**Gates.** None ran. The brief makes this round read-only with no `cargo` command of any kind, and
it changed no code. No gate ran (0 of 0).
