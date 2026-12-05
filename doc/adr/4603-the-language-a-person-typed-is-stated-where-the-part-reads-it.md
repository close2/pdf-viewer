# 4603 — The language a person typed is stated where the part reads it

Session 2546. Status: **accepted**, built. Context: ADR 4582 (its cost section); record 2543's
left finding 2; ISO 14289-1 section 7.2; ISO 32000-2 §14.9.2.2; ISO 16684-1 section 8.2.2.4.

## Context

ADR 4582 takes the claim where `update` writes a title, or `attachments --to-page` an annotation's
`/Contents`, into a document whose catalog states no `/Lang`: the text's language is determined
by nothing. The person who typed the text knows it; no plan could say it.

## Where the language comes from

From whoever took the text from the person, and from nowhere else: the command line's `--lang`,
or a host that knows the language its text field was typed in. Not guessed from the document's
own text (a guess written into the file is a claim this program cannot stand behind), and not
from this machine's locale, which says what the person reads menus in and nothing about what they
typed. The catalog's `/Lang` is not written either: it would declare the language of every page
the producer wrote, which the person did not state.

## Decision

- `update::Edit::SetInformationIn { entries, language }`: the packet's language alternatives
  (`dc:title`, `dc:description`) are written under `x-default` and under the language, ISO 16684-1
  section 8.2.2.4's shape for a default that is also a specific language
  (`xmp::Supplement::language`). A new variant rather than a field, so that no existing plan, and
  none of the owner's audit tests, changes shape.
- `attachments::OnPage::language` (`--lang` on the command line): the element the annotation is
  filed under states it as `/Lang` (§14.9.2.2: the language of what the element holds).
- Either keeps the claim the edit would otherwise take with `LanguageUndetermined`. A value that
  is not a BCP 47 tag's shape is refused (`Refusal::Pattern`).

## Cost

The information dictionary's `/Title` states no language: §7.9.2.2.1's escape sequence could
carry a two-letter code, but not every tag, and the part reads the packet. `pdf-vfs` and the
viewer pass no language yet; each is a host decision, left to the host.
