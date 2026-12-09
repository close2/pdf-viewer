# 2637 — The confined window lists the embedded files, hands a launched file over, and fetches an import

2026-12-09, `pdf-viewer-lane5`, branch `round-2637` on main `c6a08a80a` (round 2636 merged). Two parts,
with a handover between them.

- **§7.11.4's files panel (ADR 5301)**: `viewer_host::panel::ListedFile` is the listing the row
  functions read. The model's `Attachment` implements it, and so does the newtype `heard::Listed` over
  the worker's `viewer_confined::Attachment`, which carries no stream. Both windows build the panel,
  a §12.3.5 collection included, with `panel::files_panel`. Table 155's compressed size is now
  `pdf_model::attachment::compressed_size` and crosses with each file (`PDFVCF22`). A preview is asked
  per key in the next batch, and Extract's `Event::Extracted` is written by `viewer_host::saving::extracted`.
  Table 45's checksum stays the worker's to check, because only the worker holds the decoded stream.
- **§12.6.4.6's launched non-PDF (ADR 5302)**: `viewer_host::policy::launched` at
  `--launched-documents=`, the in-process decision. A program is never started. The bytes still go to
  the worker, which says the link opened nothing in this reader.
- **Annex O.4's import named by a URL (ADR 5303)**: `may_fetch_import` at `--submissions=`, a
  `Submitter` thread woken like the courier, and the answer sent as `Command::Respond`.
- **Tests**: `confined::tests::panels::the_files_panel_through_the_worker_is_the_in_process_panel`
  (the rows, the compressed-size cell, a preview's samples, Extract's file) and three in
  `confined::tests::files` (a refused document, a program, a refused fetch). Planted failures: the
  launch and the fetch fail at "never said", and a compressed size of 0 fails the row comparison.
- **A race in the first files test**: waiting for `heard.has_panels()` was not enough. A preview's
  exchange inside the same `look()` replaces `heard`, so the test now waits on `side.files`. This is
  the same mistake ADR 5293 corrected: `Heard` is one exchange's answers, not a state.
- **Not built** (in `doc/todo/15`): a collection presented at opening (Table 29 `/PageMode`), §O.2.1's
  `ef` in a tab, and `runnable.rs` at `confined.rs`'s write-then-run site (`round-2631` has not merged).
- Ledger: §7.11.4, §12.3.5, §12.3.6, Annex O `implemented` and §12.6.4.6 `departed`, all unchanged;
  the confined code and tests are added to each row.

**Gates.** Over `-p pdf-model -p viewer-host -p viewer-confined -p viewer-gtk`: fmt 0, clippy
`-D warnings --all-targets` 0, bins 0, rustdoc 0, fuzz check 0, `cargo test -p viewer-gtk --lib` 0
(99 passed). Nextest under `xvfb-run -a`: 4258 of 4259 passed, and the failure,
`every_warning_is_told`, is fixed: a warning's carrier now reaches `say` only through `tell`. That test
and the confined tests were re-run after the fix and pass. Conformance 0 (511 passed).

**Habit.** A test that waits on something `Heard` answered reads one exchange, which the next exchange
can replace. Wait on what the window kept from it. And a new window file is read by
`every_warning_is_told`'s gate: a `Said` goes to `tell`, never to `say`.
