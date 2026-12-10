# 5854 — A described namespace describes only the properties it lists

Session 2706. Status: **accepted**.
Context: ISO 19005-2 sections 6.6.2.3.1, 6.6.2.3.2 and 6.6.2.3.3 (Table 3); veraPDF rules
6.6.2.3.1-1 and -2 on `isartor-6-7-8-t02-fail-d` (two outputs each, 2b and 2u).

## Context

The witness describes `http://www.acme.com/ns/email/1/` with one property, `Receive-Date`, and its
packet states `acmeemail:Delivery-Date`. This tree passed it because `needs_a_description` asked of
a namespace no predefined schema owns only whether some description named the namespace.

## The reading

Section 6.6.2.3.1 admits a property of a predefined schema or of an extension schema complying with
section 6.6.2.3.2, and Table 3 makes `pdfaSchema:property` the list of a schema's properties. A
property the list omits is defined by no schema the packet holds, in a described namespace as in a
predefined one. **Ours was wrong.** veraPDF's second rule (-2, the value type) is the same fault
seen from the type, and is answered by the same row.

## Decision

`needs_a_description` asks for the property by namespace and name in both branches; the finding of
`metadata/extension-schemas-embedded` says which of the two absences it is. `undescribed_schemas`
lists such a property too.

## Consequences

- Test: `a_described_namespace_describes_only_the_properties_it_lists`, failing before.
- For lane 4: `undescribed_schemas` now returns the namespace a description already covers, with
  the unlisted property; a description written from it should be merged into the existing one
  rather than added as a second description of the same namespace.
- **Read against the converter (ADR 5887).** A namespace described with `Foo` whose packet also
  states `Bar` converts at 2b, and the converter writes a **second** description of the same
  namespace listing `Bar`. Ours passes the output (each property is listed by an extension schema
  naming its namespace, which is what sections 6.6.2.3.1 and 6.6.2.3.2 ask); veraPDF fails
  6.6.2.3.1-1 and -2, reading one description per namespace. Nothing this tree has read of section
  6.6.2.3 says a namespace is described once, so ours stands and the disagreement is recorded as a
  silence of the clause. **Lane 4:** merge the property into the existing description's
  `pdfaSchema:property` sequence, which is unambiguous under either reading.
