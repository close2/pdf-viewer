# 6302 — A packet in UTF-16 or UTF-32 is restated in UTF-8 before it is edited

Session 2762. Status: **accepted**. Context: ADR 6301, whose ranking found it; ADR 1004, which
records the erratum; ADR 3581, which makes an agreed erratum the standard. Clauses: ISO 32000-2
§14.3.2 as Errata Collection 3's Issue #296 corrects it; ISO 16684-1 section 7.1; ISO 19005-2
section 6.6.4 and ISO 19005-4 section 6.7.3.

## Context

The identification rows stopped nine sources: veraPDF's PDF/A-1b
`6-7-9-t04-pass-{g,h,k,l,o,p,s,t}` and its PDF/A-4 `6-7-2-1-t01-fail-e`. Each source's packet is
UTF-16 or UTF-32 behind its byte-order mark. This tree's reader decodes
them (`pdf_model::xmp`'s `decode`), so the validator read the part 1 claim and asked for part 2's.
The editors in `pdf_model::xmp` change a packet's own bytes and take UTF-8 only, so every edit
answered `WriteError::NotUtf8`, and the conversion was refused as "cannot be edited in place".

## Decision

**The converter restates such a packet in UTF-8 before any editor reads it.**
`prepare::metadata::producers_packet` is the one place a packet's bytes are taken from a stream for
editing; every editor in that module now starts from it. The restatement is a step inside the edit
the row already makes, so the report's decision is unchanged: `Mechanical`, the identification
schema.

- ISO 16684-1 section 7.1 names UTF-8, UTF-16 and UTF-32 as the encodings a packet is serialised
  in, so the three spell one text. The restatement changes no property, value or character.
- §14.3.2, as Issue #296 corrects it, requires all XMP metadata in PDF to be encoded as UTF-8
  (ADR 1004 quotes it). A conversion produces the file it writes, so the standard states the
  encoding the output takes. Nothing here is the converter's choice.
- The encoding is the one the leading mark names, asked in the order the reader asks, so the text
  edited is the text the validator judged. The mark is the stream's signature rather than a character
  of the packet, and it is not carried. The header's `begin` attribute keeps its U+FEFF, which then
  signals UTF-8.
- Bytes no mark leads, or that do not decode as their mark says, are passed on unchanged, and an
  editor's own refusal still names them (trap 5).

The fixture is `tests/archive/packet_encodings.rs`: one part 1 claim in each of the four
serialisations. A producer's property holds a character beyond the basic multilingual plane, which
UTF-16 spells as a surrogate pair. It was refused before the change, and is written after it. The
written file conforms by this tree's validator. Every conversion of the nine sources that a
packet editor had refused was run again. Those at 2b, 2u, 4 and 4e are now written, and veraPDF
passes each at its own flavour. The fence still stops them at 2a, and the 4f class at 4f.

## What it does not reach

- **A UTF-16 or UTF-32 packet with no mark.** The reader reads one as UTF-8 and reports it under
  `metadata/xmp-packets-well-formed`, an authorise-only row. Reading the encoding from the
  `<?xpacket` header instead is a change to `pdf-model`'s reader, not to this crate.
- **A packet no editor touches** keeps its encoding. `6-7-2-1-t01-fail-e` already claims part 4,
  so at target 4 no row asks for an edit, and it is written with its UTF-16 packet. veraPDF fails
  that output. Restating it needs a row that holds a file to §14.3.2's UTF-8, so that the rewrite
  is decided and reported rather than silent. That row is the validator's to add, and
  `producers_packet` is then the rewrite.
- **The validator's ruling on veraPDF `6-7-2-1-t01-fail-e.pdf`**
  (`crates/pdf-archive/tests/corpus.rs`) says §14.3.2 states no encoding, so a UTF-16 packet
  passes part 4. ADR 1004 records the erratum that makes that sentence false. Under ADR 3581 the
  file should fail. The ruling is the validator's to overturn, and the report names it for that lane.
