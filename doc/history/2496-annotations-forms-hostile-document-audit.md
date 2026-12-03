# 2496 — Annotations, forms and appearances audited for what a hostile document can make them do

2026-12-03, worked in the worktree `pdf-viewer-audit`, on main at `648acd3be`. A read-only audit
of `pdf-model`'s form and annotation layer: the field tree, §12.7.4.1's inheritance, choice
fields, variable text, popups, FDF and XFDF import, and the embedded-file and collection trees. It
also covers how `viewer-core` drives that layer in the host. It was read against CLAUDE.md
principles 3 and 2, ISO 32000-2 §12.5 and §12.7, and the XFDF specification.

Review: `doc/reviews/2496-annotations-forms-hostile-document-audit.md`. Its findings are in
`doc/reviews/2496-annotations-forms-hostile-document-audit/findings.json` (`2496-B01` to `B15`:
7 high, 6 medium, 2 low). The high ones:

- an FDF `/Kids` DAG of 64 nameless objects makes 2^64 calls, because the count charges only
  named fields;
- FDF bounds are per call, so templates sharing one `/Fields` ask for 2^40 fields, and a cut is
  silent;
- `/Opt` entries naming one shared string decode once per entry, in FDF files and in the
  document's draw path alike;
- a deep field chain's qualified names cost depth squared times `/T` length, on every frame that
  lays controls;
- `form::selected` is cubic in `/V`, `/Opt` and `/I`;
- `Lineages` copies an inherited array once per level and keeps every copy.

What holds: the field-tree walk's visited set, Brent's cycle check on `/Parent`, MAX_CODES,
rich text's three bounds, MAX_THREAD, FDF carrying and embedded-file budgets, XFDF annotation
bounds, and the name-tree and collection walks.

Two Sonnet passes: a census of prior findings, and a census of recursions, input-sized
allocations and nested loops (calibrated on where `form.rs` walks `/Kids`, which it answered
correctly). Its leads were re-read before filing. 2471-M06/M07, 2491-Q05 to Q07 and Q12,
2487-H06, 2307-S15, 2321-W51, 2332-M01/M04 to M06, 2343-C01 to C07, 2148-B08 and 2375-F04 were not
re-filed.

No question was filed. No ledger row moved.

**Gates.** None ran. The brief makes this round read-only with no `cargo` command of any kind, and
it changed no code. No gate ran (0 of 0).
