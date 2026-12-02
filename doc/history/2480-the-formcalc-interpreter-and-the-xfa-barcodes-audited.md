# 2480 — The FormCalc interpreter and the XFA barcodes audited

2026-12-02, worktree `pdf-viewer-audit`, on main at `ada37dbd2`. This was a read-only audit of
`pdf-formcalc`, read as an interpreter of hostile scripts, and of `xfa-barcode`, read against each
symbology's public source. Neither crate had been audited before.

Review: `doc/reviews/2480-formcalc-and-xfa-barcodes-audit.md`. Its findings are in
`doc/reviews/2480-formcalc-and-xfa-barcodes-audit/findings.json` (`2480-F01` to `F11`: 4 medium,
7 low).

- **F01.** An overflowing literal (`1e999`) or `for` step yields an infinity that pages 1057 and 1062
  make an error exception.
- **F02 to F04.** The budgets do not compose. Memory is bounded per value and not per run, a step can
  copy 1 MiB or a whole function body, and the stack bound is proved for one tree, not for 16 nested
  calls.
- **F05 to F08, F10.** `foreach … in ()` is accepted. The eight-digit `\U` escape is split. `break` and
  `continue` do not give their loop the value 0. The refusal table names three functions chapter 25
  does not document. `HasValue` reads Unicode white space.
- **F09.** Every host error is reported as `Unsupported`.
- **F11.** Code 39 is the one symbology with no bound on input length.

What holds: a script reaches only field values through `Host`, in the confined worker, under the
host's deadline. Code 39's tables, Data Matrix's sizes, codes and placement, and PDF417's sub-modes,
compactions, row indicators and Compact form agree with their sources. No barcode is drawn yet, so
none can carry a mark the template does not name. Annex A's 929 rows were not compared one by one,
and the `off` default in `viewer-host` was not traced. No subagent was used.

Nothing was fixed. No owner question was asked.

Ledger: no row moves; no code changed.

**Gates.** None ran. The brief forbids every `cargo` command in this round, and the round changed no
code: it added one review, its findings file and this record. No gate ran (0 of 0).
