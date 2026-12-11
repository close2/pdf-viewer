# 6686 — A constructed stream is read for the document's fonts it names

Session 2810. Status: **accepted**. Context: ADR 6629 (its left item), ADR 2534 (the second
conversion), ADR 1660 and ADR 1414 (a face of the machine's for what no compiled-in face draws), ADR 2934
(the Latin-Greek-Cyrillic pack). Clauses: ISO 19005-2 section 6.2.11.4.1, ISO 19005-4 section
6.2.10.4.1; ISO 32000-2 §12.5.5, §12.7.4.3, Table 228. Code: `crates/pdf-archive/src/survey.rs`
(`Walk::constructing`, `Survey::with_appearances`), `survey/pages.rs`, `survey/fonts.rs` (`select`),
`crates/pdf-archive-convert/src/prepare/annotations_and_attachments.rs` (`names_a_documents_font`); test
`tests/archive/constructed_appearance_fonts.rs`.

## Context

ADR 6629 read a constructed stream for the fonts' survey only where every font it named was an object
the document holds, because a font the construction writes itself lives only in the inserted stream
and preparing a substitute for it gives the first output a face it never carries. A stream naming a
`/DR` font **beside** such a font was therefore left out whole, and the `/DR` font's glyphs in it
stayed the second conversion's.

**Where a machine face meets a `/DR` font.** A plain field never does: `variable_text` asks the
machine only for a font it invented. A rich-text field does: its runs are set in the `/DA` font, and a
span whose style names a family no `/DR` defines is set in an invented face, and where that falls short,
in a face of this machine's (`rich_text::layout`'s `ask_machine`). This host's Noto Sans CJK answers
an ideograph. The planted case: the page shows beta in a `Times-Roman` only the pack's serif face
draws, cut to a subset; the field, rich text, shows a with ogonek in that font and an ideograph in a
Helvetica span. Before this change the second conversion answered `fonts/embedded-programs-define-
every-glyph-shown` with `NotdefGlyphGiven`, a box where the letter is.

## Decision

**The survey reads such a stream, and reads the construction's own fonts in it as no font.** In the
walk of a constructed stream, `select` declines a font that is a direct dictionary: after
`held_in_place` the document's fonts are references and the construction's are direct, so the one
test separates them. The text shown in a declined font is recorded nowhere — not as a selected font
and not under the undefined fonts, since the name does resolve — and the document's fonts beside it
are read as everywhere else. `constructed_ahead` keeps every stream naming at least one of the
document's fonts.

## Rejected

- **Removing the construction's fonts from a copy of the stream**: the walk would then record their
  text under the undefined fonts where a name is one of the fourteen, the double face ADR 6629 met.
- **A list of resource names to skip, passed beside each stream**: the reference test already says
  which fonts are the document's, and a second statement of it could disagree.

## Consequences

The first output's subset keeps a glyph a field shows beside a machine face, and the second conversion
settles nothing for it; the machine's face itself is embedded as before. A stream naming none of the
document's fonts (the invoice's free text) is still the second conversion's.
