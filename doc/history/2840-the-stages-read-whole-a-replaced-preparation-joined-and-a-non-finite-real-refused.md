# 2840 — The stages read whole, a replaced preparation joined, and a non-finite real refused

2026-12-12, `pdf-viewer-lane6`, `round-2840` (`main` after 2837), the audit lane: round 2837's
searched stamps, and its left items (3) and (4).

- **The stages round 2837 stamped after searching them, each read whole against `main`.** Form
  6: the level for `Operation::Save` was said to judge every save; it judges only a declining
  `preSave` (`restriction.rs::verdict` is `Proceed` for nothing asserted) — corrected, the note
  gains `restriction.rs`, `template_widgets.rs` and ADR 6205. Form's whole walk stands. Page 1:
  `rebuild` scans with `xref.rs::scan`, not `scan_for_objects` (the one-entry repair's, ADR
  0148) — corrected. Signature 3: the path is asked with the caller's revocation basis and
  anchor treatment, not `PathInputs::default`; `signature_timestamp_established` does not test
  coverage, `notes.rs`'s `signature_timestamps_instant` does; `verdicts` returns before
  `Signature::trust` is asked — three corrected. Signature 5 and the whole walk's diagram: a
  verdict follows a trusted list as well as an anchor — corrected, the note gains `command.rs`.
  Signature 4 gains ADR 1076 in its note. Signatures 1, 2 stand. Each stage was read line by
  line by a read-only reading agent and every finding checked in the code before it was edited.
- **Stages this round's edits reached**, read whole the same way: form 5 and PDF/A 3 stand, their
  notes gain the files and ADRs the prose cites; text 1 stands. Twelve stages stamped.
- **A replaced preparation is joined** (`viewer-confined`'s `Preparing::start`): `is_finished`
  says the closure returned, not that the thread exited, and the handle was dropped. Reproduced
  first: a test-only thread-local destructor holds the first preparation's thread a second past
  its answer, and the test then counted 35 threads against 34 every run. `start` now joins a
  finished thread before it starts the next, with the reason at the site; the test passes.
- **`write::object` refuses a non-finite real** (ADR 6925): it returns `Result<(), NonFinite>`
  where it wrote `0`; `UpdateError`, `SerializeError` and `LinearizeError` carry `NonFinite`
  (bitwise `Eq`, so `UpdateError` stays `Eq`). Chosen over a finite `Object::Real` (117 sites in
  nine crates) as the smaller change. Fifteen callers in `pdf-archive-convert`, `pdf-model` and
  `pdf-transform` each say what a refusal means; `variable_text::real_operand` is `real_number`.

Ledger: no row moved. `expected-failures-current.json` unchanged (empty). No owner audit file.

**Gates.** `final.sh` over the five crates edited and their 32 reverse dependencies, with
`audit-diff` and `fuzz`, on the final source (stamp `d2051051af500547`): fmt 0, clippy 0, bins 0,
windows 0, nextest 0 (11 212 of 11 212), audit-diff 0 (0 failed, 0 expected), doc 0, fuzz 0, conf
100 on this paragraph's placeholder alone (539 of 540); `-p conformance` on this record: 0 (540 of 540).

**Left, in order.** (1) Q2326's answer, then C07. (2) Q2312's answer, then `quorra-print`'s list.
(3) A document opened after launch is prepared nowhere. (4) Q2302, ADR 6614. (5) No test yet
drives `serialize`/`serialize_linearized` to `NonFinite`; the update and `object` are tested.
