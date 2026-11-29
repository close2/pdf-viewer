# 2366 — Fuzzing, audited against what reads untrusted bytes

A read-only round on main at `e686f9c17`, worked in the worktree `pdf-viewer-audit6`. It built
nothing. It audited the 53 fuzz targets against every reader of document, network and worker-wire
bytes: what each target reaches, whether a harness runs the product's budgets, what the seeds miss,
whether each crash became a test, and whether any target rotted. The review is
`doc/reviews/2366-fuzzing-audit.md`. Its findings are in
`doc/reviews/2366-fuzzing-audit/findings.json`: 8 findings, 5 medium and 3 low.

- **Z01.** §9.10.3's `ToUnicode::parse` is its own 1 130-line parser. No target fuzzes it, and no
  seed reaches it.
- **Z02.** §12.7.3.4's rich text (XHTML, CSS, layout) is about 6 900 lines in a private module.
  No target reaches it.
- **Z03.** No target reaches the readers of a signed document: `/Sig`, DSS and VRI, the timestamp
  token's TSTInfo, and ESS.
- **Z04.** No target opens the viewer on fuzzed bytes, so page labels (read on every open), the
  outline and name trees run on no fuzzed input.
- **Z05.** Five syntax targets fuzz under limits 8 to 256 times below `Limits::DEFAULT`.
- **Z06 to Z08.** The vfs and transform brokers' wire decoders have no target. CI's fuzz job is
  advisory and runs unseeded. No target runs the PDF/A survey or the assembly operations.

Reviews 2307 to 2346 were checked for overlap. 2307-S12, 2307-S13 and 2318-X09 still stand and are
not filed again. The crasher claim holds: every recorded crash has a test, and the slow units are
triaged by hash on purpose. Three Sonnet subagents carried the censuses, and their claims were
spot-checked by grep before they were filed. No owner question was needed.

**Gates.** The brief made this round read-only, with no `cargo` command of any kind, because disk
is the machine's limit and the lane has no build directory. The round changed documentation only.
No gate ran (0 of 0).
