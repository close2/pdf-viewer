# Q2196 — May Table 15's `/Size` sentence be obeyed, retiring the audit test that pins its departure?

Asked by round 2695, 2026-12-10. **Not blocking**: §7.5.5 stays `departed` until answered.

## The situation

ISO 32000-2 Table 15: "Any object in a cross-reference section whose number is greater than this
value [`/Size`] shall be ignored and defined to be missing by a PDF reader." ADR 2346 departed from it
because, obeyed, 65 corpus files are rebuilt by §C.4's scan and `issue15716.pdf` loses its page. ADR
5766 re-reads that against principle 5: the rebuilds are §C.4's licence at work, the lost page is the
producer's own numbering, and the writers' hazard is closed by ADR 2362. A construction is built and
tested, and kept as a patch among round 2695's files (`size-rule.patch`). Your audit test
`crates/pdf-syntax/tests/cross_references.rs::an_explicit_current_entry_past_size_is_retained_by_the_chosen_departure`
pins the departure ("This pins the chosen recovery behavior; it is not an assertion of ISO
conformance"), so the round did not change it.

## The question

May the sentence be obeyed? (a) **Yes**: apply the patch, the audit test is retired (or rewritten to
assert the sentence), §7.5.5 goes to `implemented`, and `issue15716.pdf` shows no page while the 65
others draw as now through the rebuild. (b) **No**: the departure stands on the ground the audit test
states, and ADR 5766's argument is recorded as declined.
Recommended: (a) — principle 5's direction; the cost is one malformed file's page and a slower open of
65 malformed files.
