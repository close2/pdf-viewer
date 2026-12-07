# 4991 — The preferences dialogue states the language the reader types in

Session 2598. Status: **accepted**. ADRs 4191, 4957, 4958; `doc/questions/Q2092`.

## Context

ADR 4957 gave every window the typing language from `--typing-language` or POSIX `LC_CTYPE`, sent
before each save, and left the preferences dialogue without a field for it: a reader started from a
desktop launcher could not override the platform's reading.

## Decision

The GTK and Qt preferences dialogues hold a third entry, starting on `Preferences::typing_text` —
the tag a save would state now, the platform's where none was stated — and accepted with the other
two through `NativeWindow::preferences_chosen_with_typing` and `Preferences::set_with_typing`. The
entry is read by `Typing::word`, the command line's own parser, so a tag overrides `LC_CTYPE` as
`--typing-language` does and the empty entry states none. A tag of the wrong shape, like a budget
that is no number, is said and changes none of the three: a dialogue accepted with one bad field has
not said what the reader wanted of the others. Like the author and the memo, it is held in the
window's state for its life and written to no file (ADR 4191).

The C ABI's dialogue record and Windows' own keyboard input language are not this decision: the C
caller states the language with `quorra_typing_language`, and Windows' input language is read
through calls outside `viewer-host`.
