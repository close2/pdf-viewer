# 2343 — Optional content and forms data exchange, audited

A read-only round on main at `c548d828a` that built nothing, worked in the worktree
`pdf-viewer-audit6`. It audited optional content against ISO 32000-2 §8.11. It audited FDF, XFDF
and the submit-form action against §12.7.8, §12.7.6.2 and XFDF 3.0. The review is
`doc/reviews/2343-optional-content-and-forms-data-audit.md`, and its findings are in
`doc/reviews/2343-optional-content-and-forms-data-audit/findings.json`: 12 findings, 2 high, 6
medium and 4 low.

- **C01.** An FDF or XFDF field that states no value clears the target field's value.
- **C02.** An annotation that an `/OC` group hides is still clickable and focusable, and a host
  still lays a control over it.
- **C03, C04.** A choice exported by its export value, and a button exported by its `/Opt` string,
  do not survive re-import.
- **C05, C06.** XFDF multiple selections keep one value. Rich values are never exported.
- **C07, C08.** The FDF UTF-8 marker. SubmitPDF with GetMethod sends an empty request.
- **C09 to C12.** A query after a fragment, a print-time panel comparison, and two documentation
  findings.
- **What holds.** Visibility expressions and policies, the configuration's base state and intent,
  `/AS` with its overlays, every Table 240 bit, and the submission policy's four levels.

Reviews 2307 to 2340 and 2038 were checked for overlap, and nothing was filed twice. No owner
question was needed.

**Gates.** The brief made this round read-only, with no `cargo` command of any kind, because disk
is the machine's limit and the lane has no build directory. The round changed documentation only.
No gate ran (0 of 0).
