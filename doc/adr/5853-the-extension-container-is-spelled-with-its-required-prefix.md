# 5853 — The extension schema container is spelled with its required prefix, and is a bag

Session 2706. Status: **accepted**.
Context: ISO 19005-2 sections 6.6.2.2 and 6.6.2.3.3; ADR 5821 (the cross-check); veraPDF rule
6.6.2.3.3-1 on `isartor-6-7-8-t02-fail-a` and `-c` (four outputs, 2b and 2u).

## Context

The converter's outputs of `isartor-6-7-8-t02-fail-a` carry their extension schemas under
`pdfaExt:schemas`, in the container's own namespace; those of `-fail-c` state
`pdfaExtension:schemas` as an `rdf:Seq`. This tree passed both; veraPDF fails both.

## The reading

Section 6.6.2.3.3 names `pdfaExtension` as the container schema's required prefix, in the same way
it names one for each of its four value types, and section 6.6.2.2 says a prefix carries no meaning
except where one is identified as required. `container_faults` held the four value types' fields to
their prefixes and never asked the container's own property. Table 2 also types the container a
bag of schema descriptions, and the row accepted any array. **Ours was wrong** on both.

## Decision

`metadata/extension-schema-container-fields` reports a container spelled with another prefix, as a
misspelling (`ContainerField::misspelled`): the namespace, the name and the bag are the producer's.
It reports a container that is an array other than a bag as a fault of shape, not a misspelling.
`REQUIRED_PREFIXES` gains the container's pair, so a writer respelling from it respells the
container too.

## Consequences

- Tests: `the_container_is_spelled_with_the_prefix_the_subclause_requires` and
  `the_container_is_a_bag`, each failing before.
- For lane 4: `pdf-transform/src/archive/prepare/metadata.rs`'s `prepare_respellings` reads
  `REQUIRED_PREFIXES`; whether `xmp`'s respelling reaches a top-level property as well as a
  structure field is the converter's to confirm on this witness. A `Seq` container holds the
  producer's own descriptions, so restating it as a `Bag` moves no content; the converter today
  treats a non-misspelled container fault as content it cannot supply.
