# 3913 — Character data outside every simple value is cut from the packet

Status: implemented, in `pdf-model` (`xmp::remove_stray_character_data`) and `pdf-transform`
(`archive::prepare::metadata::prepare_headers`, the rewrite `stray-character-data-removed`, and
`archive::decision`'s row `metadata/xmp-character-data-only-in-simple-values`). Session 2303,
`doc/todo/72`'s zero-document sites. Context: ISO 19005-2 section 6.6.2.1, ISO 19005-4 section 6.7.2.1,
ISO 16684-1 section 7.2; ADR 0965, ADR 1942, ADR 3905.

## The gap

The row was refused by name (`NotBuiltYet`): the reader already named every element holding stray
text, and the only remover in `pdf_model::xmp` took a property name. No held document reaches the
row, so the witness is planted: an identification packet with text directly in its
`rdf:Description` and a `CDATA` section beside the `rdf:li` of a `dc:subject` bag. veraPDF 1.30.3
fails it at 6.6.2.1 tests 4 and 5 and 6.6.4 test 1 (2b), and at 6.7.2.1 tests 4 and 5 and 6.7.3
test 1 (4).

## Decision

1. **The span is the reader's own.** `Reader` records the span of every text and `CDATA` token in
   each open element. Where `carries_stray_character_data` names the element, its spans are the
   cut, so the population cut is exactly the population the validator reports. A UTF-8 byte-order
   mark is carried across in front of the spans, which are offsets past it.
   Only the cut's own walk records spans (`Reader::keep_spans`), so `Xmp::parse`, which the viewer
   runs on the launch path, allocates nothing for them.
2. **Stated, not mechanical, and not a loss.** A run outside every simple value is no value of the
   data model, so the packet states the same properties afterwards. Neither a property nor a value
   goes, so nothing is asked of a profile. The text is still the producer's, so the report says it
   went (`Answer::Stated`).
3. **In the header cut's pass.** Both cuts leave the RDF's properties as they were, so the
   character data goes in `prepare_headers`, before the writers that rewrite the RDF, and every
   later writer starts from those bytes. `Headers` records which stream took which cut, and the
   stream writer counts each where it is carried.
4. **Read back.** A packet that still holds stray text, or whose properties differ after the cut,
   declines the source by name.

## Measured

The witness converts at 2b and 4 with no profile, and veraPDF 1.30.3 calls both outputs PASS.
Before this change both were refused at the row.

## Rejected

- **A loss to authorise.** That would put a profile's permission in front of removing text no
  reader of the metadata can read as anything, which is the refusal ADR 1942 says a profile must not
  be needed for.
- **A fresh packet.** That would discard the producer's bytes to remove a few that mean nothing.
