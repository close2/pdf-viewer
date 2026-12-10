# 5942 — An unlisted property is listed in its namespace's own description

Session 2717. Status: **accepted**.
Context: ISO 19005-2 sections 6.6.2.3.1–6.6.2.3.3; ADR 5854 (the row), ADR 5887 (the converter read
against it), ADR 3339 (a schema described inside the producer's container).

## Context

Since ADR 5854, `pdf_archive::undescribed_schemas` reports a property its namespace's description
does not list. The converter answered it with a second description of the same namespace. Ours
passes that output; veraPDF fails 6.6.2.3.1-1 and -2, reading one description per namespace.
Nothing read of section 6.6.2.3 says how many descriptions a namespace may have (ADR 5887 records
the silence), and one description is unambiguous under either reading.

## Decision

A namespace the packet already describes gains the property as one more item at the end of that
description's `pdfaSchema:property` sequence, or in a `pdfaSchema:property` of its own where the
description states none (`pdf_model::xmp::describe_properties`, the walker `describe_fields` uses
for a value type's fields, given a `Shape` so that it finds either kind of description). The
fields written are the ones ADR 1245 writes for a new description. A namespace described nowhere in
the packet is described as before; one described twice, or in a form no item can be added to, is
refused by name (`DESCRIPTION_NOT_EXTENDED`), since a further description would make it worse.

## Consequences

- Test: `a_property_its_schemas_description_leaves_out_is_listed_in_that_description`, failing
  before (two descriptions of the namespace); its output passes ours and veraPDF 1.30.3.
- A namespace described in the catalog's packet and used in another stream is still described in
  that stream's own container: `describe_properties` edits one packet.
