# 4957 — The host states the typing language before each save

Session 2594. Status: **accepted**, built in `pdf-model`, `viewer-core`, `viewer-confined`,
`viewer-ffi`, `viewer-host` and the four windows. Context: ADR 4941 (its left item, the host's
route); ADR 4603 (where a person's language comes from); ADR 4175 (the author's route, whose shape
this takes); ISO 14289-1 section 7.2; ISO 32000-2 §14.9.2.2.

## Decision

1. **`pdf_model::view::LanguageTag`**, a tag held to §14.9.2.2's BCP 47 shape when it is made
   (`LanguageTag::stated`, the empty text being none). `ViewState::set_typing_language` takes one
   and can no longer fail: a tag of the wrong shape is refused where it enters — the command line,
   the wire, the C ABI — and nothing past them carries one.
2. **`viewer_core::Command::TypingLanguage(Option<LanguageTag>)`**, on `Command::Author`'s rule:
   held by the viewer for every open document and every later one.
3. **The confined protocol's kind 66**: the tag as text, the empty text for none; a tag of the
   wrong shape is `ProtocolError::Unbuildable`.
4. **`quorra_typing_language(viewer, tag, events)`** in the C ABI: null or empty states none, a
   tag of the wrong shape is `QUORRA_OUT_OF_RANGE`. It takes no struct by value, so
   `QUORRA_ABI_VERSION` does not move; ADR 4903's two entry-point counts rise by one (452 exported,
   430 `unsafe`), and the C# interop declares it.
5. **`viewer_host::typing`**: `--typing-language <tag>` (the empty text for none) is the reader's
   word; without it, `typing::platform` reads POSIX's `LC_CTYPE` category — `LC_ALL`, `LC_CTYPE`,
   `LANG`, in POSIX's order — as `language-TERRITORY`, `C` and `POSIX` naming none. `Typing::before`
   answers `Command::TypingLanguage` for `Command::Save` alone, as `modification::before` answers
   the clock, and the GTK, Qt and C ABI windows and `quorra` run it there. The environment is read
   on the first save and kept; the launch sends nothing.

## Why `LC_CTYPE` and not ADR 4603's refusal of the locale

ADR 4603 refused the machine's locale because it "says what the person reads menus in" — that is
`LC_MESSAGES`. `LC_CTYPE` is the other category: the character classes text is entered in, and the
locale an X input method is chosen by. It is what the platform says about typing, which is ADR
4603's own admissible source ("a host that knows the language its text field was typed in"), and
`LC_MESSAGES` is still never read. It remains a platform default, not the person's word: the word
overrides it, and the empty word turns it off. Whether the owner wants it on by default is
`doc/questions/Q2092`.

## Cost

Windows sets none of the three variables, and its input language is the keyboard layout's, which
a crate holding `#![forbid(unsafe_code)]` cannot ask; a Windows window states none unless the C ABI
caller (the WinUI host) states one. The preferences dialogue has no field for the language yet.
