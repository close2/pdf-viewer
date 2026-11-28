# 2315 — An error-handling audit against principle 1

A read-only round on main at `6485f55b4`, built nothing; worked in the worktree
`pdf-viewer-audit3`. It audited what the repair census does not hold: discarded errors, `expect`
and `panic!` arguments, panics reachable from input, errors that lose their type, and placeholders.
The review is `doc/reviews/2315-error-handling-audit.md`, and its findings are in
`doc/reviews/2315-error-handling-audit/findings.json`: 17 findings, none high, 8 medium and 9 low.

- **The most serious** are E01 and E05. In E01, the repair census stops reading a file at its first
  test module, which hides 1 042 production lines of `pdf-font/src/metrics.rs` and 18 sites there.
  In E05, the XFA redaction's shared-binding check passes exactly where it cannot follow a binding.
- **Fail-open or silent discards** (E03, E06–E11): a shading `/Matrix` filtered to its numbers, an
  unsearchable CRL read as "not listed", an undecodable embedded file skipped by the PDF/A row, and
  objects a redacted copy or a merge could not place.
- **Types lost** (E04, E12–E15): a font program's budget refusal reported as a corrupt font; `String`
  errors at the media worker's and the transport's wire, in the host's policy reads and in `pdf-model`.
- **Scope and lints** (E02, E16, E17): `pdf-colour` reads the file and is outside ADR 3477's three
  crates; `indexing_slicing` and `unreachable` are not linted.
- **What holds**: no `unwrap`, `todo!`, `catch_unwind` or placeholder outside tests; every `expect`
  and `panic!` carries an argument and none judged is wrong; `pdf-syntax` and `pdf-model` drop no cause.

A grep census calibrated against the workspace lints, then three Sonnet subagents, one per class;
each row that became a finding was re-read here. No owner question was needed.

**Gates.** The brief made this round read-only, with no `cargo` command of any kind, because disk is
the machine's limit and the lane has no build directory; the round changed documentation only. No
gate ran (0 of 0).
