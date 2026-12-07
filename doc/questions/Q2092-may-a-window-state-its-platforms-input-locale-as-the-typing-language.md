# Q2092 — May a window state its platform's input locale as the typing language by default?

Asked by round 2594 (ADR 4957). Nothing is blocked: the route is built and the default below is
what the tree does until an answer says otherwise.

## The situation

A note or a field value a person types into a document claiming PDF/UA must have its language
declared where it differs from the document's (ISO 14289-1 section 7.2), and only the person's
host can say what that language is (ADRs 4603, 4941). ADR 4603 refused "this machine's locale,
which says what the person reads menus in". Round 2594 was asked to give the windows a preference
that reads "the platform's own UI or input language, read on first use, never at launch,
overridable".

## What the tree does now

Without `--typing-language`, a window reads POSIX's `LC_CTYPE` category (`LC_ALL`, `LC_CTYPE`,
`LANG`) at the first save — the input side of the locale, never `LC_MESSAGES`, the menus' — and the
save states it as `/Lang` where the note's text inherits another language. `--typing-language
<tag>` overrides it and `--typing-language ""` turns it off. A Windows window reads nothing; the C
ABI caller states one with `quorra_typing_language`.

## The question

1. Keep it: the platform's input locale is the default, the word overrides it (what is built).
2. Off by default: nothing is stated until the reader types `--typing-language` or a host calls
   `quorra_typing_language`; a typed note under a catalog without `/Lang` takes the claim, by name.
3. Ask once: the first save that would state a language asks the person, offering the platform's.

The cost of 1 is that a person typing German on a machine set to `en_GB` saves German text
declared as English; the cost of 2 is that most saves into such documents take the claim.
