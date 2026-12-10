# 5950 — Section 6.6.2.3 does not say a namespace is described once

Session 2718. Status: **accepted**; nothing is built. Answers ADR 5887's open reading of 5854.
Context: ISO 19005-2 section 6.6.2.3 and its Tables 2 to 6; ISO 19005-4 section 6.7.2.3;
ISO 16684-1:2012 (the preview held to section 7.2); veraPDF rules 6.6.2.3.1-1 and -2.

## The reading

Every sentence of section 6.6.2.3 and its tables was read (cited, not quoted:
`doc/third-party-data.md`):

- 6.6.2.3.1 asks that each property belong to a predefined schema or to an extension schema
  complying with 6.6.2.3.2. It counts nothing.
- 6.6.2.3.2 asks that each extension schema have its description embedded in the referencing
  stream or the catalog's, and that each table's fields be present. It states no count; and it
  foresees a schema described in more than one place, since a stream other than the catalog's may
  extend or replace some or all of a schema inherited from the catalog's.
- Table 2 makes `pdfaExtension:schemas` a **Bag** of Schema structures; Tables 3 to 6 define the
  fields. No table or sentence asks that two members name different namespaces.
- ISO 16684-1:2012's held text never uses the word *schema*: its data model is properties named by
  namespace URI and local name. The PDF/A extension description is part 2's own construction, so
  XMP has no rule on it to borrow. Part 4 drops the container entirely (6.7.2.3 points at ISO
  16684-2).

**Verdict: silent.** ADR 5887's record stands: a second description of an already described
namespace, listing the property the first omits, complies; veraPDF's one-description reading is
recorded as its own, and no row or test is added.

## Consequences

- Nothing changes in the validator. Lane 4's merge of the property into the existing description
  (ADR 5854) remains the output both readings accept, and is still preferred for that reason.
