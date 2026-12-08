# 2615 — The first save that states the typing language asks the person once

2026-12-08, `pdf-viewer-lane4` on main 5b5d4d5a4 (round 2611 merged). The owner's A2092, option 3.
- **Where the save decides it (ADR 5125)**: `ViewState::save_reads_typing_language` — the document
  claims ISO 14289 and the save writes text the person typed — answered as
  `Query::SaveReadsTypingLanguage` (confined kind 45 both ways; C ABI
  `quorra_save_reads_typing_language`).
- **Where the window decides (ADR 5125)**: `viewer_host::typing::Typing` is `Unasked`, `Asking` or
  `Stated`; `NativeWindow::typing_ahead` runs before every command in the GTK, Qt and C ABI
  windows' loops and holds the first such save behind `ask_typing_language`, offering the
  platform's `LC_CTYPE` reading, read then and never at launch. Answers: a tag; none ("State
  none", the claim taken as ADR 4957's empty word takes it); a malformed tag puts it again with
  the reason; closed saves nothing and the next save asks. The word, a changed preferences entry
  and `quorra_typing_language` skip it; a preferences entry left as shown leaves it unasked.
  Remembered for the window's life, not on disk (no launch-time read; ADR 4191's reason).
- **Each host presents it**: GTK a modal window (`host/typing.rs`); Qt a `QDialog`
  (`QtUpdate::typing_language`); the C ABI window `QUORRA_OWED_TYPING_LANGUAGE` (22, count 23),
  answered by `quorra_window_typing_language` (tag, empty, or null for closed), shown by the
  Windows host (ADR 5127; 459 entry points, 437 `unsafe`, the ABI version 2); `quorra`, with no
  text entry, states none and says `typing::CANNOT_ASK` once. The confined window saves nothing.
- **BCP 47 (ADR 5126)**: `pdfua::is_language_tag` was a subtag-shape check beside
  `structure::well_formed_language_tag`'s RFC 5646 grammar (ADR 0724); it is now that grammar.
- **Tests**: pdf-model `a_save_reads_the_typing_language_where_typed_text_meets_a_claim`,
  `a_stated_language_is_held_to_bcp_47_s_grammar`; viewer-host `typing` (4) and `preferences` (1
  new); GTK `typing_tests` (3), Qt `language_question` (2), viewer-ffi `window::typing_tests`
  (2) and the C program's answer calls; quorra headless (1). The host walks share
  `tools/conformance/test-support/typing_question.rs`.

**Left, in order.** (1) The confined window's save, which presents the question through the same
seam when it is built. (2) Windows' keyboard input language as the offered answer (ADR 4957's
cost). (3) Record 2594's left 1 and 3.

**Gates.** Over pdf-model, viewer-core, viewer-confined, viewer-host, viewer-gtk, viewer-qt,
viewer-ffi and viewer-ui: fmt 0; clippy `-D warnings --all-targets` 0; `platform-check --lint
x86_64-pc-windows-gnu` found quorra's call of the removed `Typing::before` (fixed; clippy of
viewer-ui then 0); pdf-sandbox and the worker bins 0; nextest `--lib --bins --tests -j 8` under
`xvfb-run -a` with pdf-transform, viewer-device, viewer-accessibility and print-windows: 7330 of
7333, the three count assertions this change moves (confined query count, the header's owed
kinds, the C program's kind count), updated and passing on rerun; manifest difference none;
rustdoc private of the eight 0; fuzz `cargo check --bins` 0; conformance 0 after `git add -N`.
