# 5533 — A note a person types into is written with carriage returns

Session 2666. Status: **accepted** and **built**. Context: ISO 32000-2 §12.5.6.2 as Issue #90
corrects it (ADR 3581), §7.3.4.2, §7.5.6; ADRs 1721, 1726, 1798. Code:
`crates/pdf-model/src/popup.rs` (`as_written`, `as_written_offset`),
`crates/pdf-model/src/view/markup.rs` (`ViewState::set_note_text`),
`crates/viewer-ui/src/bin/quorra/typing/annotations.rs` (`note_typed`). Tests: `pdf-model`
`popup::tests::a_note_s_paragraphs_are_written_with_carriage_returns` and
`popup::tests::a_caret_stands_between_the_same_characters_once_the_note_is_written`; `viewer-core`
`headless::a_retyped_note_s_paragraphs_are_separated_by_carriage_returns_through_save_and_reopen`;
`quorra` `typing::annotations::tests` (two); `viewer-gtk`
`confined::tests::pressing::a_note_s_text_typed_through_the_worker_is_the_note_s_text_as_in_process`;
`viewer-qt` `host::tests::a_note_typed_into_the_qt_editor_separates_its_paragraphs_with_carriage_returns`.

## Context

§12.5.6.2, with the words Issue #90 (published on pdf-issues.pdfa.org) inserts: *When providing the
Contents key, if separating text into paragraphs, a CARRIAGE RETURN (0Dh) shall be used and not, for
example, a LINE FEED character (0Ah).* ADR 1798 read the reader's half and left the writer's: a note
retyped with `Edit::SetNoteText` is written by §7.5.6's update (ADR 1721), and `quorra`'s Enter
inserted a line feed, GTK's `TextBuffer` and Qt's `QTextDocument::toPlainText` hand back their own.

## Decision

1. **The model holds a retyped note as it will be written.** `ViewState::set_note_text` stores
   `popup::as_written(text)`: a line feed is a carriage return, and a carriage return with the line
   feed after it — one break to every window (ADR 1798) — is one carriage return, so the paragraphs
   a window showed are the paragraphs written. One place, below every caller: the three windows, the
   confined worker's protocol and the C ABI (`quorra_*`'s note text) all reach it, and no host can
   write a line feed between a note's paragraphs.
2. **`quorra` types the clause's separator itself.** Its Enter inserts `\r`, and because its caret is
   a byte offset into the text the core answers, the edit is sent as written and the caret moved by
   `as_written_offset`: a line feed the note came with is one byte as its carriage return is, a pair
   is one byte fewer, and a caret between a pair's halves stands before it (ADR 1798 section 2). A
   key that changes nothing sends nothing, so moving through a producer's CR LF note never rewrites
   it. Undo replays the log (ADR 1787) and the caret is clamped to the answered text, as before.
3. **The toolkits' editors keep their own spelling.** GTK's buffer and Qt's document hold their
   own line separators while a person types, and neither is reset from the answered text while it is
   open: the editor's offsets stay the toolkit's, and only the text handed to the core changes.
   GTK's `NoteStyle::style` compares the buffer with the answered text only for a rich window, which
   a retyping makes plain (ADR 1721); Qt's `styleNote` already spells the answered breaks as line
   feeds before comparing. Converting in each toolkit as well would be a second copy of point 1.
4. **The saved string reaches a reader as a carriage return.** §7.3.4.2 reads an unescaped end of
   line in a literal string as a line feed, so the round trip through save and reopen is the test
   that the writer escapes it; it does.

## Not decided here

§12.5.6.6's free text is a markup annotation too, and `Edit::SetFreeText` still hands its text
through unchanged; its `/Contents` is also what §12.7.4.3's variable text lays out, so its breaks are
a separate reading, left in `doc/todo/30`.
