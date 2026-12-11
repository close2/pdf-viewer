# 6373 — An XMP packet is held to UTF-8 at part 4, and the converter restates it there

Session 2771. Status: **accepted**. Carries out ADR 6326. Context: ADR 1004, which records the
erratum; ADR 3581, which makes an agreed erratum the standard; ADR 6302, whose restatement this
rewrite writes. Clauses: ISO 19005-4 section 6.7.2.1; ISO 32000-2 §14.3.2 as Issue #296 corrects
it; ISO 16684-1 section 7.1; XML 1.0 section 4.3.3.

## The row

`metadata/xmp-packets-encoded-as-utf-8` binds part 4 and its two flavours, and reports every
metadata stream whose bytes are not UTF-8. Part 4 holds every metadata stream to what §14.3.2 makes
one, and under ADR 3581 the corrected §14.3.2 asks for UTF-8. Parts 2 and 3 embed the packet in
ISO 32000-1:2008, which states no encoding (ADR 6326 has the reading).

- **One question answers every case.** UTF-8 never writes a byte FEh or FFh, so a UTF-16 or
  UTF-32 byte-order mark is never UTF-8, and UTF-8's own mark is UTF-8. The message names the
  encoding a mark states.
- **What `pdf_model::xmp` does with a packet no mark leads**: `decode` reads it as UTF-8 and
  nothing else, which is XML 1.0 section 4.3.3's rule for an entity with neither a mark nor an
  encoding declaration. Bytes that are not UTF-8 are `XmpError::NotText`, reported under
  `metadata/xmp-packets-well-formed` at every target and under this row at part 4. A UTF-16
  packet with no mark whose characters are all ASCII is valid UTF-8 with a NUL beside each
  character; XML admits no NUL, so it is the well-formed row's finding, and this row's question
  answers yes. The reader is unchanged.
- A stream that does not decode is the well-formed row's, as for every packet row beside it.
- Both of part 4 section 6.7.2.1's sentences that reach a stream name the row in
  `coverage.rs`: the catalog's stream as §14.3.2 defines one, and every stream's packet.
- `tests/corpus.rs` no longer adjudicates `6-7-2-1-t01-fail-e`: the file fails under section
  6.7.2.1, which is agreement.

## The converter's answer is `Mechanical`

`Rewrite::PacketRestatedInUtf8` (`packet-restated-in-utf-8`). ISO 16684-1 section 7.1 makes UTF-8,
UTF-16 and UTF-32 three spellings of one text, so the restatement changes no property, value or
character, and the encoding it writes is the standard's. `producers_packet` already restates a
packet for every editor (ADR 6302); the rewrite writes that restatement where no editor touches
the packet. It is prepared in `prepare_headers` after the two framing cuts, whose bytes are UTF-8
already, and it is counted wherever the stream is written.

**Declined, and refused by name** (`PACKET_NOT_RESTATED`): bytes no mark names; bytes that do not
decode as their mark says; and a packet that opens with an XML declaration naming another encoding
than UTF-8. XML 1.0 section 4.3.3 makes a document in another encoding than its declaration names a
fatal error, so the restated text would carry a false declaration. `producers_packet` now returns
such a packet unchanged, so the editors refuse it as `NotUtf8` instead of writing that declaration.
A packet this tree cannot read fails the well-formed row as well, whose fresh packet answers both.

**No profile names the row.** A rewrite that loses nothing never stops a conversion (ADR 1233), so
a `site` entry for it would say nothing. ADR 6326's "the three profiles' site entries" are not
needed.

## Consequences

- `a_packet_is_held_to_utf_8_at_part_four_alone` failed first, with no row. The converter's
  `a_part_four_packet_in_utf_16_or_utf_32_is_restated_in_utf_8_though_nothing_else_edits_it` failed
  first twice: with no row, nothing was reported; with the row and no answer, the conversion was
  refused and the census named the row.
- The conversion of `6-7-2-1-t01-fail-e` to 4 is now `Mechanical` (`packet-restated-in-utf-8`)
  and veraPDF passes it at 4, where ADR 6302 found it failing; its conversion to 4e, which restated
  through the identification editor already, still passes veraPDF at 4e.
- §14.3.2's ledger note now says what is, rather than that a doc comment is owed a correction.
