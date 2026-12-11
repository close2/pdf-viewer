# 6407 — An XML declaration naming a packet's encoding is respelled with the bytes

Session 2775. Status: **implemented**. Amends ADR 6373's decline. Context:
`crates/pdf-archive-convert/src/prepare/metadata.rs` (`restated_in_utf8`, `declared_encoding`);
ADR 6302 (the restatement), ADR 6373 (part 4's row); XML 1.0 section 4.3.3; ISO 16684-1 section 7.1.

## Context

The restatement into UTF-8 declined a packet that opens with an XML declaration naming another
encoding. The declaration would then be false of the restated bytes, and XML 1.0 section 4.3.3
makes a document in another encoding than its declaration names a fatal error.

## Decision

- **A declaration naming the encoding the packet's mark names is respelled to name UTF-8 along with
  the bytes.** That is `UTF-16` behind a UTF-16 mark or `UTF-32` behind a UTF-32 mark, compared
  without regard to case as section 4.3.3 compares them. Nothing is lost. Section 4.3.3 makes the
  encoding declaration a statement about the bytes, so a restatement that changes both keeps it
  true. The declaration is the document's prolog, which ISO 16684-1 section 7.1 leaves outside the
  XMP serialisation (its second NOTE), so no property, value or character changes. The decision is
  `Mechanical`, under the same `packet-restated-in-utf-8`, whose report sentence now names the
  declaration.
- **A declaration naming yet another encoding is still declined**, for example ISO-8859-1 behind a
  UTF-16 mark. It is false of the producer's bytes already, so respelling it would repair the packet
  rather than restate it. The refusal sentence now says that. Other names for the mark's own
  encoding (`ISO-10646-UCS-4`, a byte-ordered label) are declined with it, which keeps a
  restatement only where the name is the mark's beyond doubt.

## Tests and evidence

`packet_encodings::a_packet_whose_xml_declaration_names_its_encoding_is_restated_naming_utf_8`
runs all four serialisations. It failed first, refused as not built, and now passes. The packet
written is the claim's text in UTF-8, its declaration naming UTF-8 in the producer's own quotes.
`a_packet_whose_xml_declaration_names_another_encoding_than_its_mark_is_refused` replaces the
decline test, keeping the sentence. For veraPDF, `6-7-2-1-t01-fail-e.pdf` was given an incremental
update whose packet opens `<?xml version="1.0" encoding="UTF-16"?>`. Refused before this change, it
is now written at 4. This tree holds the output conforming, and veraPDF's PDF/A-4 profile finds it
compliant, with no rule failed. No corpus source carries such a declaration, so no corpus
conversion moves.
