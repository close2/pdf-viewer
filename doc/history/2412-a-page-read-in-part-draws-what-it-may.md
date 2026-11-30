# 2412 — A page read in part draws what it may, and each reading answers for itself

A fix round on main at `2464f3f9b`, in the worktree `pdf-viewer-lane3`. It took review 2391's
four low findings in redaction and archive (Y13, Y14, Y18, Y19). Each got a test that was first
run against the tree without its fix and seen to fail. ADR 4083 records the decisions.

- **Y13.** `undrawn`'s search reads a page's content with its decode report. Where the report is
  not empty, the page reaches every entry of its resources, as a form that does not decode
  already did. Test `redact.rs::a_page_whose_content_does_not_decode_keeps_the_form_it_inherits`
  covers truncated Flate and an unknown filter. It calls `redact_asking`, because `redact`'s
  survivor check cannot see what such a page draws.
- **Y14.** `adopt` clears the copy index of the sequences in a form it puts in place. Test
  `redact.rs::an_adopted_tagged_form_is_named_once_by_its_own_reference` failed with two MCRs.
- **Y18.** `Alternates` keeps one obstacle per reading, and `decide` refuses a row with its own.
  Test `archive/claimed_edition.rs::one_readings_refusal_does_not_answer_for_the_other` failed
  with the tags row given the iccMAX sentence.
- **Y19.** The survey records the streams each one reached. It clears their leading and colour
  spaces when a revisit clears the parent's. Test
  `survey::tests::a_second_leading_reaches_the_forms_its_form_invokes` failed with `Some(14.0)`.

The owner's audit test `survey/graphics_state/annex_q_audit_tests.rs` builds `Walk` literally. It
gained the two new fields, `reached` and `walking`. Its assertions are unchanged.

Ledger: 8.10.1, 14.7.5.2 and 14.7.5.4 remain `implemented`, and 12.5.6.23 remains `departed`.

**Gates.** fmt 0 and clippy `-D warnings --all-targets` 0 over `-p pdf-archive -p
pdf-transform` with their reverse dependents (`pdf-vfs`, `viewer-core`, `viewer-host`,
`viewer-ffi`, `pdf-retrieve`); `pdf-sandbox --bins` 0; nextest `--lib --bins --tests` of the same
set 0 (3415 passed); rustdoc of `pdf-archive` and `pdf-transform` 0; `cargo test -p conformance`
0 (487 passed) after this paragraph was added; it was 101 before it, for this record's missing gates line.
