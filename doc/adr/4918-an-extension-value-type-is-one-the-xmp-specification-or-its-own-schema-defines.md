# 4918 — An extension value type is one the XMP Specification or its own schema defines

Session 2589. Status: **accepted**, built in `pdf-archive` (`table/metadata.rs`,
`extension_property_value_types_are_defined`, `value_type_is_defined`) and `pdf-transform`
(`decision/metadata.rs`, `prepare/metadata.rs`). Context: ISO 19005-2 section 6.6.2.3.3 (the
sentence below Table 4, Table 6); ADRs 1991, 2131, 4813; record 2576's left item 3.

## Context

`metadata/extension-property-value-types-are-defined` was `Check::Unchecked`. Tables 4 and 6 type
`pdfaProperty:valueType` and `pdfaField:valueType` an *open* choice; the sentence below Table 4
draws its edge: a value type defined in the XMP Specification or a custom one the extension schema
itself defines, and Table 6 confines a field's type to the same extension schema.

## Decision

1. **Defined** is: a simple or structured type of the XMP Specification by name (the tables
   `SIMPLE_TYPES` and `STRUCTURE_TYPES` already held), `Lang Alt`, an array of one (`Bag`, `Seq`,
   `Alt` and the item), a choice of a simple type (`Open Choice of`, `Closed Choice of`, or the
   bare choice), or a `pdfaType:type` of the **same** schema description. Names compare as
   written: XMP names are case-sensitive.
2. **The row is its own**, because the table already carries it and the coverage sentence names
   it; an absent `valueType` stays the container row's finding.
3. **The remedy is the container row's cut.** Nothing in the file says which type the producer
   meant, so the description goes with the properties only it described, under
   `metadata-property` (ADR 2131). `extension_container_fields` returns both rows' faults and
   `incomplete_schema_descriptions` counts the description, so one cut answers both rows.

## Evidence

The veraPDF corpus comparison reads 0 in its `over` and `missed` columns at
6.6.2.3.3. The census of the types the veraPDF corpus and the PDF/UA samples state
(`scratch/agent/r2589/valuetypes.txt`) finds none a pass file states outside the reading: the
TWG's `A029-pdfa2-pass-d` types its property `customType` and defines it in the same description,
the PDF/UA-2 files' `Bag declaration` and `Bag claim` are defined in theirs, and the reference
suite's `Open Choice of Integer`, `ResourceRef` and `URL` are the specification's.

## Rejected

- **Restating an undefined type as `Text`**: choosing a type nobody stated (ADR 4813's reason).
- **A letter-case restatement** as ADR 4813 makes for the category: no witness states a defined
  type in other letters; it is the next step where one does.
