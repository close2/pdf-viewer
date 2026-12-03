# 2489 — XFA on main audited: the form crate and the model's packets

2026-12-03, worked in the worktree `pdf-viewer-audit`, on main at `4c4b087cd`. A read-only audit
of `crates/xfa-form` and `crates/pdf-model/src/xfa*` against `doc/questions/A1607`, ADRs 4277 and
4278, and XFA 3.3 chapters 4 and 8, Appendix B and the template reference.

Review: `doc/reviews/2489-xfa-on-main-audit.md`. Its findings are in
`doc/reviews/2489-xfa-on-main-audit/findings.json` (`2489-Z01` to `Z15`: 1 high, 7 medium,
7 low). The high one is the positioned layout's quadratic scans under a budget that bounds count
and not work. Five medium ones are valid templates laid out or merged wrong without a decline:
a field's `ui` and output picture, a draw's non-text content, `caption` and `para`, a field's
template default, and prototypes. The other two medium ones are PDF vocabulary inside `xfa-form`
and two uncertainties the XFA redaction does not go whole on.

The premises held: no `pdf-*` package is in `xfa-form`'s graph and the gate reading it is real;
the API is marked unstable; the XML reader bounds depth and element count and expands no declared
entity; the static half draws from the AcroForm alone. The brief's "every repair noted" did not
hold in full (Z09, Z10).

A Sonnet subagent read `canonical.rs` and `picture/format.rs` against chapters 24 and 26; two of
its items were checked here and filed as Z14.

No ledger row moved and no question was filed.

**Gates.** None ran: the brief makes this round read-only with no `cargo` command of any kind,
and it changed no code. No gate ran (0 of 0).
