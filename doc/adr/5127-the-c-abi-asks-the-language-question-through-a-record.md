# 5127 — The C ABI asks the language question through a record

Session 2615. Status: **accepted**, built in `viewer-ffi`, its header, the C# interop and the
Windows host. Context: ADRs 5125, 4903, 5039, 4957, 0737.

## Decision

1. **`quorra_save_reads_typing_language(viewer, *reads)`** answers `Query::SaveReadsTypingLanguage`
   for a session, so a caller driving the viewer itself can ask its person before a save, and
   `every_query_reaches_the_abi.rs` names it.
2. **`QUORRA_OWED_TYPING_LANGUAGE` (22)**: a window owes the question as a record of four lines —
   the title, the question, the entry's starting text (the platform's reading, or the answer sent
   back) and why it was sent back, empty the first time. `QUORRA_OWED_KIND_COUNT` is 23.
3. **`quorra_window_typing_language(window, answer)`** answers it: a tag, the empty text for none,
   or null where the question was closed; a tag of the wrong shape is said and the record owed
   again. Through `NativeWindow::typing_language_answered` and `typing_language_withdrawn`, the
   seam the Rust windows answer through.
4. **`QUORRA_ABI_VERSION` stays 2**: no struct crosses by value, and an entry point or an owed kind
   added is one an old caller never meets unless it saves into a claiming document — where a caller
   built before this answers nothing, and its saves into such a document wait, which is why the
   Windows host in this tree shows the record. Both entry-point counts rise by two, to 459
   exported, of which 437 are `unsafe` (`unsafe_position.rs`, `header_and_library_agree.rs`).

## Cost

A caller that ignores the new record kind holds its first save into a claiming document until it
answers. A window's caller that wants no question states a language, or none, through
`quorra_window_preferences_typing` first; a session's caller asks nothing unless it chooses to,
and states with `quorra_typing_language`.
