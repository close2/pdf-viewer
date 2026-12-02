# 2481 — The accessibility layer audited

2026-12-02, worktree `pdf-viewer-audit`, on main at `4c6add6e1`. A read-only audit of
`viewer-accessibility`, read whole, as a screen-reader user meets it. Also read were the routes it
consumes in `viewer-core` and `pdf-model`, and the three windows' calls into it.

Review: `doc/reviews/2481-accessibility-layer-audit.md`. Its findings are in
`doc/reviews/2481-accessibility-layer-audit/findings.json` (`2481-A01` to `A09`: 2 high, 5 medium,
2 low).

- **A01.** An `Artifact` element's descendants are published and spoken (Table 375).
- **A02.** No document string is sanitised before D-Bus. A U+0000 reaches the bus.
- **A03.** A click goes to the centre of the element's whole place, not the annotation it names.
- **A04.** An `/ActualText` over 255 bytes is silently dropped from the text interface.
- **A05.** A tagged document's unreached page offers no text (Q1675).
- **A06.** Untagged text carries no catalog `/Lang`.
- **A07.** The tree is built on every page change with no assistive technology attached.
- **A08, A09.** A comment contradicting ADR 2086, and corpus counts in comments.

What holds: logical order within a page, `/Alt`, `/E` and `/ActualText` substitution, the role
table, table headers, field values and states other than read-only, the untagged sentences, and the
launch path. 2325's open findings were not filed again. No subagent was used.

Nothing was fixed. One owner question was asked: Q1675.

Ledger: no row moves; no code changed.

**Gates.** None ran. The brief forbids every `cargo` command in this round, and the round changed no
code: it added one review, its findings file, one question and this record. No gate ran (0 of 0).
