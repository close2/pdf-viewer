# 5941 — An extension container stated as a sequence is restated as a bag

Session 2717. Status: **accepted**.
Context: ISO 19005-2 sections 6.6.2.3.2 and 6.6.2.3.3; ADR 5853 (the row reads the container's
shape), ADR 5887 (round 2710's reading of the converter against it), ADR 2131 (the narrower cut).

## Context

Since ADR 5853 the validator fails a `pdfaExtension:schemas` whose value is not an `rdf:Bag`. The
converter read every such fault as a field the file does not carry, so a container written as an
`rdf:Seq` was refused, and under `metadata-property` discarded with every property it described.

## Decision

1. **A container stated as an `rdf:Seq` is renamed an `rdf:Bag`, before anything is cut**
   (`extension_container::restated_as_bag`, through the new `pdf_model::xmp::seq_as_bag`, the
   rename `one_item_bag_as_seq` makes the other way). Section 6.6.2.3.2 gives the container the
   type `Bag Schema`; the items are the producer's own descriptions and every one stays. The one
   thing the sequence says that the bag does not is that their order means something, and no clause
   gives an order of schema descriptions a meaning, so the rename is `ExtensionSchemaSpellings`'
   mechanical answer and nothing is authorised. The reading is asked again of the renamed packet;
   any fault left goes to the respelling or the cut as before.
2. **An `rdf:Alt` is not renamed.** It states that its items are alternatives to one another, which
   is a claim about what they mean; dropping it is not a rename, so it stays the cut's, at
   `metadata-property`.

## Consequences

- Test: `a_container_stated_as_a_sequence_is_restated_as_a_bag_and_keeps_every_description`,
  failing before (`Unauthorised { .., ExtensionContainerDiscarded }`); its output passes ours and
  veraPDF 1.30.3.
