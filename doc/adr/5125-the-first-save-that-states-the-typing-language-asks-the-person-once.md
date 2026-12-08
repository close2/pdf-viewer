# 5125 — The first save that states the typing language asks the person once

Session 2615. Status: **accepted**, built in `pdf-model`, `viewer-core`, `viewer-confined`,
`viewer-host`, the GTK, Qt and C ABI windows and the Windows host. Supersedes ADR 4957's item 5 in
its default: the platform's reading is no longer stated unasked. Context: `doc/questions/A2092`
(the owner's option 3); ADRs 4603, 4941, 4957, 4991, 4191; ISO 14289-1 section 7.2; ISO 32000-2
§14.9.2.2.

## Context

ADR 4957 had a window without `--typing-language` state POSIX's `LC_CTYPE` reading as the language
of what its person typed. Q2092 named the cost — German typed on a machine set to `en_GB` saved as
English — and the owner chose option 3: "Prompt the user once on the first save that would declare
a typing language, offering the platform's input locale as the pre-filled choice", the word and
`quorra_typing_language` still skipping it.

## Decision

1. **Which save "would declare" one is the core's to say**: `ViewState::save_reads_typing_language`
   — the document claims ISO 14289 and the save writes text the person typed (an addition of their
   own stating a `/Contents`, a note of the file's they retyped, a field value entered as text) —
   answered across the boundary as `Query::SaveReadsTypingLanguage` (confined kind 45 both ways).
   It passes the freeze's test: the claim is in the file and the typed text in the edit log, and
   no host holds either. It does not ask whether the language *differs* from what the text
   inherits, which needs the language the person is about to be asked.
2. **The decision is `viewer_host::typing`'s, for every window**: `Typing` is `Unasked`, `Asking`
   or `Stated(Option<LanguageTag>)`. `NativeWindow::typing_ahead` runs before every command in each
   window's loop; for a `Save` with nothing stated whose core answers true, it holds the save and
   calls the toolkit's one required method, `ask_typing_language`, with `Question::offered` — the
   platform's `LC_CTYPE` reading, read then and never at launch. The words are `typing::QUESTION`
   and its two answers, in every window.
3. **The answers**: a tag (held to BCP 47, ADR 5126) is stated and the held save made; the empty
   answer, "State none", states none and the save takes the claim by name as ADR 4957's empty word
   does; a tag of the wrong shape puts the question again holding it, with the reason; a question
   closed saves nothing and the next save asks again. A second save while the question is up is
   held and the person told.
4. **The word skips it**: `--typing-language <tag>` or `""`, the preferences dialogue's entry when
   changed, and the C ABI session's `quorra_typing_language` are statements, and nothing is asked.
   A dialogue accepted with the language's entry as it showed it — empty, for an unasked window —
   leaves the window unasked rather than stating none.
5. **Each toolkit presents it**: GTK a modal window (`host/typing.rs`); Qt a `QDialog` raised by
   `QtUpdate::typing_language`; the C ABI window a `TYPING_LANGUAGE` owed record answered by
   `quorra_window_typing_language` (ADR 5127), which the Windows host shows as a `ContentDialog`.
   The confined window saves nothing yet; when it does it presents the question through the same
   method, and one that could not would say so and state none — never the platform's reading
   unseen.

## Remembered for the window's life, and no longer

The answer is held in the window's `Preferences`, beside the author and the memo budget, for every
document the window opens until it closes. It is not written to a file: a stored answer would be
read at a later launch, which `CLAUDE.md` section 2 forbids on the launch path, and would state a
language on a day the person typed another without being asked — ADR 4191's reason for not storing
the author's name. A person who wants it every time types `--typing-language`.

## Cost

A person saving into a claiming document meets one more dialogue per window. A save that would
state nothing once the language is known — the person types the document's own language — still
asks, because the core cannot know that before the answer.
