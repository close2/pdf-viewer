# 4582 — Text written where the catalog states no `/Lang` takes the PDF/UA claim, by name

Session 2543. Status: **accepted**, built. Context: ISO 14289-1 section 7.2; ISO 14289-2 section
8.4.4; ISO 32000-2 §14.9.2.2; ADRs 4346, 4358.

## Context

Part 1 section 7.2 asks that the natural language of text be determined, and part 2 section 8.4.4
says "The language of all content and text strings shall be specified". Part 1 does not require
the catalog's `/Lang`, and the veraPDF corpus's `7.2-t21` to `7.2-t34` pass files have none: each
string states its own language instead — `dc:title` carries an `en-US` alternative beside
`x-default`. The corpus gate found two writers that add text into such a file and keep the claim
while veraPDF fails it: `update` setting a title writes `dc:title` as `x-default` alone (rule
7.2-33), and `attachments --to-page` writes the annotation's `/Contents` (rule 7.2-24). Both
readings follow the clause: text whose language nothing in the file determines.

## Decision

The language of a person's title, or of a file's description or name, is not this program's to
guess. Where `pdfua::language_undetermined` — the catalog states no non-empty `/Lang`, the default
§14.9.2.2 gives every string that declares none — both writers settle with
`Unshown::LanguageUndetermined`, and the output drops the identification and says why. With a
`/Lang` nothing changes.

## Cost, and what would remove it

A host that knows the language the person typed in could pass it, and the title's alternative and
the filed element's `/Lang` could state it; no plan carries a language today, so that is an
interface change, filed as the record's next item rather than guessed here.
