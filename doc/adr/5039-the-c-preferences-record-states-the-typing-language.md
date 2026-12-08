# 5039 — The C ABI's preferences record states the typing language

Session 2604. Status: **accepted**, built in `viewer-ffi` (`quorra_window_preferences_typing`,
`Window::offer_preferences`), its header, the C# interop and `c/drive_a_window.c`. Context: ADRs
4191, 4903, 4957, 4991; record 2598's left item 2.

## Context

ADR 4991 gave the GTK and Qt dialogues a third entry, the language the reader types in, and left
the C ABI's: its `PREFERENCES` record carried the author and the memo budget, and
`quorra_window_preferences` answered those two. A C caller could state the language only on a
session, through `quorra_typing_language`, which a window's own dialogue does not reach.

## Decision

1. **The record carries the third entry**: the author, a line feed, the memo budget, a line feed,
   and `Preferences::typing_text` — the tag a save would state now, the platform's where none was
   stated, empty for none.
2. **One entry point answers all three**, `quorra_window_preferences_typing(window, author, memo,
   typing)`, through `NativeWindow::preferences_chosen_with_typing`, so a tag is read by the
   command line's own parser and a bad one, like a bad budget, is said and changes none of the
   three. `quorra_window_preferences` stays for a dialogue of two entries and leaves the language
   as it was.
3. **`QUORRA_ABI_VERSION` stays 2**: no struct crosses by value; a function added is a symbol an
   old caller never looks up. Both entry-point counts (`unsafe_position.rs`,
   `header_and_library_agree.rs`) rise by one, to 456, of which 434 are `unsafe`.

## Cost

A caller that split the record at its first line feed and read the rest as the budget now reads
`64\nen-GB` and is told the budget is not a number. The record's text is documented per kind and
a by-value shape is the only thing the version number guards (ADR 0737); the one caller in the
tree, the Windows host, reads the three entries.

## Consequences

`window::preferences_tests` reads the record's three entries and its answers back; the C program
presses Control + Shift + P, answers `de-AT`, reads it back from the next record, answers a tag of
the wrong shape and finds all three unchanged, and is refused a null tag by status.
