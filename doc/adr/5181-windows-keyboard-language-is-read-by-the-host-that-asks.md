# 5181 — Windows' keyboard language is read by the host that puts the question

Session 2622. Status: **accepted**, built in `viewer-host` (`typing::Source`), the C ABI's
`QUORRA_OWED_TYPING_LANGUAGE` contract and the Windows host (`Quorra.App/KeyboardLanguage.cs`).
Context: ADRs 4957 (its stated cost: Windows offered nothing), 5125, 5127, 2510, 4903;
`doc/questions/A2092`; records 2594, 2598 and 2615, each Left 2.

## Context

ADR 5125's question starts its entry on the platform's reading, POSIX's `LC_CTYPE` category. Windows
keeps no input language in the environment: text is entered in the language of the active keyboard
layout, and the layout is a property of a thread. Microsoft Learn's "GetKeyboardLayout function
(winuser.h)" returns a thread's active input locale identifier, whose low word is the language
identifier of the input language, and "LCIDToLocaleName function (winnls.h)" names an identifier as
a locale name such as `de-AT` (paraphrased; the titles are the citation). So a Windows window
offered an empty answer.

## Decision

1. **The library reads no input language on Windows.** `viewer_host::typing::Source` names where a
   platform states it: `Locale` (the environment, read as before) and `KeyboardLayout`, which reads
   nothing from the environment; `Source::HERE` is `KeyboardLayout` on Windows. A `LANG` an MSYS or
   Cygwin shell left behind is not the keyboard the person types on.
2. **The host that puts the question reads the layout, as it puts it.** On Windows the window that
   asks is the C ABI's, and the thread that owns it and receives its keystrokes is the host's: the
   library has no handle to it and may be called from another. The WinUI host's dialogue runs on
   that thread, so `KeyboardLanguage.OfThisThread()` is `GetKeyboardLayout(0)` there, its low word
   named by `LCIDToLocaleName` with the default sort (no sort suffix). It is read when the record
   arrives — the first save that states the language — and never at launch: the layout changes
   while the window is open, and the launch path reads nothing it does not need.
3. **The cue is in the record, not a new entry point.** A `TYPING_LANGUAGE` record whose starting
   text and reason are both empty is the first asking with nothing read; a host whose platform
   states the input language elsewhere starts the entry on its own reading. A tag sent back with a
   reason is the person's text and is never replaced. The header and `OwedKind::TypingLanguage`
   say so; no entry point is added, so ADR 4903's counts stay.
4. **No `unsafe` in Rust for it.** The two calls are `unsafe` in every Rust binding; `viewer-host`
   forbids `unsafe`, and `viewer-ffi` holds its `unsafe` to the ABI's own forms
   (`tests/unsafe_position.rs`). The host already reads platform facts through `LibraryImport` and
   hands them over (`DisplayRefresh.cs`, ADR 2510); this is the same layer.

## Consequences

- The person still sees the reading before anything is stated, as A2092 asks; the library still
  holds the answer to BCP 47's grammar (ADR 5126), so a name Windows writes that is not a tag is
  refused with its reason.
- Tests: `typing::tests::the_platform_s_reading_follows_its_source` (Linux, the seam);
  viewer-ffi's first record gives no reason; `Quorra.Chrome.Tests` names 0x0C07, 0x0409, 0x241A and
  0 and reads the running thread's layout on Windows (the notebook: `de-DE`), and is compiled, not
  run, by `tools/dotnet-check.sh` elsewhere.
- The GTK and Qt windows are not built for Windows; were one built, it would offer nothing until its
  host read the layout the same way.
