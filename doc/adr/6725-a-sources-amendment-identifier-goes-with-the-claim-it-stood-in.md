# 6725 — A source's amendment identifier goes with the claim it stood in

Session 2815. Status: **accepted**. Context: ADR 6534 (whose last consequence left this open),
ADR 0947, ADR 2051, ADR 3581; ADR 0187 on citing ISO 19005. Code:
`crates/pdf-archive-convert/src/prepare/metadata.rs` (`prepare_metadata`'s comment; nothing in its
behaviour changes). Tests: `crates/pdf-archive-convert/tests/archive/amendment_claims.rs`.

## The reading

ISO 19005-2 section 6.6.4 names `pdfaid:amd` and `pdfaid:corr` as optional identification
properties, each naming the amendment or the corrigendum that defines the version of the part a
file conforms to. They are part of the claim: with the part number and the level they say which
document the file says it meets. ISO 19005-4 section 6.7.3's Table 2 states a part number, a
revision year and, for the two annexes, a conformance property; it states no amendment or
corrigendum property at all.

A converted output makes a claim of its own. Where the source already claims the target's part and
level, every identification requirement holds, and the converter writes no claim: ADR 0947 changes
nothing no failed requirement asked for. Where the target is another part or level, an
identification requirement fails, and the claim the converter writes is the converter's, checked
by `pdf_archive` against the part as this tree reads it (the published text with the agreed
errata, ADR 3581) and against no amendment or corrigendum.

- **Another part.** A part 2 identifier names a version of part 2, and part 4's table states no
  such property: carried into a part 4 claim it would name a version of part 4 nobody defined. A
  part 4 source's identifier, outside its own table, names nothing part 2 defines either.
- **Another level of the same part.** The identifier names a version of the part, not of a level,
  but the claim is new, and the converter checked the output against no amendment. Restating the
  source's identifier would claim conformance to a version the conversion did not check against.

So neither crosses into a claim the conversion writes. Neither is refused: the document loses no
content, only the source's statement of which version it met, and that statement belonged to the
claim being replaced, as the source's part number and level do. Nothing asks for it to be
recorded: ISO 19005-2 section 6.6.6 and part 4 section 6.7.5 ask for the conversion's actions on
the content, and the claim is the packet's own subject.

## Decision

- **Dropped where the conversion writes the claim**, carried where it does not. This is what the
  converter already does: `pdf_model::xmp::restate` cuts the identification namespace whole, under
  both spellings (ADR 2051), and runs only where a requirement whose remedy is
  `Rewrite::IdentificationSchema` failed. A record appended for another rewrite (a header's, say)
  edits the producer's packet without restating the schema, so the identifiers stay.
- The behaviour is pinned by five tests: a 2b source with each property kept at 2b, kept with a
  record appended, dropped at 4 and at 2u, and a part 4 source's dropped at 2b. Every output
  conforms by `pdf_archive`; veraPDF 1.30.3 finds all eight outputs compliant at their flavour,
  which agrees with this reading rather than defining it.

## Consequences

- The report says nothing new: the claim is listed as `identification-schema`, and the
  identifiers go with it.
- Should an amendment or corrigendum to either part be published and read into `pdf_archive`, the
  converter's own claim could then name it; that is a new reading, not this one revisited.
