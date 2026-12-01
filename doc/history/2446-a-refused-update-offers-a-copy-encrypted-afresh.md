# 2446 — A refused update offers a copy written whole and encrypted afresh

A writer round on main at `4c192ef66` (`pdf-viewer-lane3`), building record 2439's route for ADR
4172's refusal; each step's test was red at HEAD (it did not compile). ADRs 4219 and 4220.

- **`pdf_syntax::write::fresh_copy` (ADR 4219).** The closure of `/Root` and `/Info` is written
  whole, with the edit log's replacements and new objects in place. The closure walk moved down
  from `pdf-transform`'s optimise into `pdf_syntax::serialize` (`copy_closure_with`, `place_edits`,
  `Substitute`), and optimise now calls it. The copy keeps the same handler and revision under a
  new `/ID`. At revisions 2 to 4, Algorithm 2 derives the key anew from that identifier and
  Algorithm 4 or 5 the `/U`. `/O` is kept, so both passwords open the copy. Test:
  `encryption_fixtures::a_file_keyed_on_no_identifier_is_saved_as_a_copy_encrypted_afresh`, at
  revisions 2, 3 and 4 with the user and owner passwords. A planted defect (no re-keying) made it
  fail at "the copy opens with user".
- **`ViewState::save_with` and `Saving` / `SaveError` (ADR 4220).**
  `SaveError::offers_fresh_copy` marks ADR 4172's refusal. Test:
  `syntax_suite::fresh_copy_save`, a revision 2 file without `/ID` that the test builds itself.
- **`Command::SaveFreshCopy`, `Event::FreshCopyOffered`, `Event::FreshCopy`.** A refused save
  answers with the offer and writes nothing, and the copy carries the edit. Test:
  `viewer-core/tests/fresh_copy.rs`.
- **Wire and C ABI.** Confined event 33 and 34, command 64. `QUORRA_EVENT_FRESH_COPY_OFFERED` 34,
  `QUORRA_EVENT_FRESH_COPY` 35, `quorra_save_fresh_copy`, owed kind 21 `QUORRA_OWED_FRESH_COPY`,
  `quorra_window_fresh_copy`. The stated counts moved: entry points 405 to 407, event kinds 34 to
  36, owed kinds 21 to 22. The C# interop gained the same lines.
- **The save chooser.** `NativeWindow::offer_fresh_copy` and `fresh_copy_chosen` are
  implemented by GTK (a modal window), Qt (`QtUpdate::fresh_copy` and a `QMessageBox`), and the C
  ABI window (an owed record). The Windows host shows a `ContentDialog`. The copy goes beside the
  document as `<stem>.fresh-copy.pdf`, never over a file. The winit and confined windows say the
  refusal. Tests: `saving::tests::a_fresh_copy_is_written_beside_the_document_and_never_over_it`,
  `chrome_tests::a_refused_save_puts_up_the_fresh_copy_chooser_and_cancel_writes_nothing`, and
  `menus_and_keys::a_refused_save_asks_for_the_fresh_copy_chooser_with_the_refusal`.

Not built: Windows (`ring` needs `x86_64-w64-mingw32-gcc`; no `dotnet`). Ledger: no row moved, as
§7.5.6, §7.6.4.3.2, §7.6.4.4.3, §7.6.4.4.4 and §14.4 stay `implemented`.

**Gates.** These ran over ten crates: pdf-syntax, pdf-model, pdf-transform and the seven `viewer-*`.
fmt gave 0 and clippy `-D warnings --all-targets` gave 0. The `--bins` build gave 0. Nextest ran 7187
tests and 6 failed. All six were viewer-ffi's stated counts, now level, and the viewer-ffi rerun
passed 111 of 111 against an empty `expected-failures-current.json`. Rustdoc gave 0, fuzz gave 0,
and conformance gave 0. The counted launch (`--round 2446 launch`) gave 0, with 37 figures banded.
