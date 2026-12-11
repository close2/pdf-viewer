# 6629 — The fonts a constructed appearance shows are part of what the embedding reads

Session 2803. Status: **accepted**. Context: review 2380 finding V04; ADR 2534 (the second conversion),
ADR 2838 (one record of subset names), ADR 2934 (the Latin-Greek-Cyrillic pack), ADR 1105 (the population
after section 6.3.1's removal). Clauses: ISO 19005-2 sections 6.2.11.4.1 and 6.2.11.7.2, ISO 19005-4
sections 6.2.10.4.1 and 6.2.10.7; ISO 32000-2 §12.5.5, §12.7.4.3. Code: `crates/pdf-archive/src/survey.rs`
(`Survey::with_appearances`), `survey/pages.rs` (`annotations`), `crates/pdf-archive-convert/src/prepare.rs`,
`prepare/annotations_and_attachments.rs` (`constructed_ahead`, `held_in_place`), `to_unicode.rs` (`derive`);
test `tests/archive/constructed_appearance_fonts.rs`.

## Context

The font embedding decides from the survey of the source which glyphs a subset keeps, which widths a
restated program states and which codes a derived `ToUnicode` map covers. The appearances the conversion
constructs (section 6.3.3's, and Table 224's for a cleared `NeedAppearances`) are built afterwards, and
§12.7.4.3 lays a field's value out in the `/DA` font its `/DR` names: the stream names that font object
by reference, so in the written file the font renders codes the embedding never saw. Three cases were run.

- **A font only a field shows** (the finding's planted case): the source fails no font requirement, the
  first output fails the embedding requirement at the appearance, and ADR 2534's second conversion embeds
  the face. The outputs pass veraPDF at 2b and 4. As a defect, this premise is refuted.
- **A font a page and a field both show, embedded whole** (the shipped Helvetica face): the field's
  letters are in the program whatever the survey saw, and the first output stands.
- **A font cut to a subset**: a page shows beta in a `Times-Roman` only the pack's serif face draws, and
  the field shows a with ogonek and Zhe in the same font. The subset held beta alone, the first output
  failed `fonts/embedded-programs-define-every-glyph-shown` at the field's two codes, and the second
  conversion answered it with `NotdefGlyphGiven`. The field drew two boxes where its value is, in a file
  our validator and veraPDF both pass. This premise holds.

## Decision

**The survey the fonts are prepared from is the source together with the appearances the conversion
will construct**, read by the validator's own walk.

- `Survey::with_appearances(document, constructed)` walks each given stream as the normal appearance of
  the annotation its key names. It is walked on the page whose `/Annots` lists that annotation, beside
  every appearance the annotation already states. `of` and `ledgered` are the same walk with nothing
  constructed.
- `constructed_ahead` builds both constructions once, before `prepare_fonts`. It works on a copy of the
  numbering and on a record of subset names of its own. The streams `streams_numbered` gave numbers are
  put back in place, so that a machine face's program is read as the embedded program it is.
- **Only a stream whose fonts are all objects the document holds is read**
  (`names_only_the_documents_fonts`). A font dictionary the construction writes itself — a `/DA`
  font no `/DR` defines, or a face from this machine — lives only in the stream the conversion
  inserts, and no rewrite of the document's objects reaches it. When the first pass read such a
  stream, it prepared a substitute the first output never carried, and the running example's
  invoice reported its `/Helv` face twice. Such a stream stays the second conversion's, as before.
- That survey goes to `prepare_fonts` and to `to_unicode::derive`, and every other rewrite still reads
  the source's.
- **The construction can run ahead because it reads only the source.** `for_annotation_in` takes the
  document and the record of subset names, and nothing the embedding writes. So the streams written after
  the fonts show the same codes in the same fonts. Only a machine face's subset tag can differ, and that
  tag is not a code.

## What it costs

A conversion that constructs nothing pays nothing: the map is empty, and `derive` walks once as before.
One that constructs pays one more construction and one more walk of the document for the fonts' survey.
It pays this only where a fonts' survey or the `ToUnicode` derivation is asked for. That is less than the
second conversion this replaces for the subset case. The subset case also stops losing the field's glyphs.

## Rejected

- **Reading the constructed streams in the converter**: a second interpreter of content. ADR 2534 §3
  rejected it for the same reason, since it is the one reader that could not be held to the validator's.
- **One survey for every rewrite, built with the appearances**: section 6.3.1's removal, which decides the
  population (ADR 1105), is prepared after that survey. Every other rewrite would also read content the
  second conversion answers today. That change is its own argument, and V04 does not ask for it.
- **Raising the font rows for a font only a constructed appearance shows**, so that the first pass embeds
  it: the second conversion already gets this case right. Moving it to the first pass would re-argue ADR
  2534 for speed alone.

## Consequences

- A glyph that only a constructed appearance shows is kept in the subset the embedding cuts, and its code
  is in a map `derive` writes. A field the embedding cannot draw is refused by the font rows by name,
  instead of being given `.notdef`.
- A font only a field shows is still embedded by the second conversion.
- A field whose value also needs a machine face is left out whole, because a survey reads a stream
  whole. So a glyph its `/DR` font shows in that stream is still the second conversion's. That case
  needs, at once, a subset that was cut and a value no `/DR` font can encode.
- A page face and a field's `/DR` face that the source never embedded are now both embedded by the
  first pass. ADR 2534's test of that case now finds nothing settled. The free-text test, whose `/Helv`
  no `/DR` defines, still holds the second conversion's condition.
- The test that fails first needs the pack. It is `#[ignore]`d without it, like its siblings in
  `lgc_pack.rs`, and the round's gate runs it with `QUORRA_LGC_PACK` set.
