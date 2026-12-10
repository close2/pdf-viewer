Status: complete
Given: 2026-12-10, in conversation — transcribed by the round
Owes: apply round 2695's `size-rule.patch`, retire or rewrite `crates/pdf-syntax/tests/cross_references.rs::an_explicit_current_entry_past_size_is_retained_by_the_chosen_departure` to assert Table 15's `/Size` rule, and move §7.5.5 from `departed` to `implemented` (ADR 5766)

> Q2196: unless there is a good reason to suspect that this is a spec but, obey it

Reading: Option (a) is chosen: obey Table 15's `/Size` sentence. There is no reason to suspect a specification bug — ignoring cross-reference entries with object numbers `>= /Size` is an intentional PDF rule, and the affected corpus files are malformed producers whose `/Size` under-reports their xref entries (65 of which still draw via §C.4 rebuild, and `issue15716.pdf` loses its page). Apply `size-rule.patch`, update/retire the audit test, and move §7.5.5 to `implemented`.
