# 6559 — A custom value type describing no field fixes no form

Session 2794. Status: **accepted**, built in `crates/pdf-archive/src/table/metadata.rs` (`item_form`).
Context: ADR 2632 (a described property held to its form), ADR 6557's census, `TechNote 0010` A020 and
A029. Clauses: ISO 19005-2 sections 6.6.2.3.1 and 6.6.2.3.3 (Table 5).

## The disagreement

The TWG's `A029-pdfa2-pass-d` describes `veraCustom:customProperty` with the custom type `customType`,
whose `pdfaType:field` is absent, and states the property as text. veraPDF passes it; this tree failed
`metadata/properties-use-known-schemas`, because `item_form` read every custom type as a structure.

## Reading

Table 5 describes a custom type by its name, the namespace and prefix of its fields, a description and
the description of its structured fields; the structure is given by those fields and nothing else. A029
lets `pdfaType:field` be absent and reads the absence as an empty array, and A020 validates a value on its
type alone, setting aside what a description's prose says. So a type describing no field states nothing a
value could contradict: holding it to a structure invented a form, which ADR 2632's narrow reading
(under-report rather than invent) already excludes. **Ours was wrong.**

## Decision

`item_form` answers `None` for a custom type describing no field; one describing a field stays a
structure. `extension_schema_structure_fields` still fails a structure stating a field such a type does
not describe (`6-6-2-3-3-t03-fail-b`). The converter's `prepare_properties` cuts what
`properties_outside_their_description` names, so it keeps such a property as the checker now passes it.
Test: `a_custom_type_describing_no_field_fixes_no_form`, failing before.
