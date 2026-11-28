# 2336 — The script engine audited against the JavaScript for Acrobat API Reference

A read-only round on main at `6efcad871` that built nothing; worked in the worktree
`pdf-viewer-audit6`. It audited the form-script event model, the `AF*` library, the realm's object
model and the script worker's confinement against ISO 32000-2 §12.6.3, §12.6.4.17 and §12.7.3 and
Adobe's reference at `ab3b42a7`. The review is `doc/reviews/2336-script-engine-audit.md`, and its
findings are in `doc/reviews/2336-script-engine-audit/findings.json`: 7 findings, none high, 3
medium and 4 low.

- **S01.** A script's uncaught throw discards its edits and its `event.rc`, so a validate that
  refused and then threw is accepted.
- **S02.** A calculated value never runs its field's validate.
- **S03.** A typing keystroke's `event.change` is the whole new text.
- **S04 to S07.** `event.value`'s type, `/CO`'s silent cut and silent absence, and per-keystroke
  one-call calculations.
- **What holds.** No route leaves this document and this viewer. `Scripts` is `off` by default. The
  commit order holds, and the `util` methods match the reference. `printd(0)`'s offset follows
  §7.9.4 rather than the reference's example, which is principle 5.

Reviews 2307 to 2333 were checked for overlap, and nothing was filed twice. No owner question was
needed.

**Gates.** The brief made this round read-only, with no `cargo` command of any kind, because disk
is the machine's limit and the lane has no build directory. The round changed documentation only.
No gate ran (0 of 0).
