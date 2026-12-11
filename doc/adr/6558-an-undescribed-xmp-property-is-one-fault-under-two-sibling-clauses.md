# 6558 — An undescribed XMP property is one fault under two sibling clauses

Session 2794. Status: **accepted**; a ruling, no predicate changes. Context: ADR 6557's census; ADR 2632.
Clauses: ISO 19005-2 sections 6.6.2.3.1 and 6.6.2.3.2.

## The disagreement

Two `format-corpus` files claiming 2b (`jhove-errors/PDF-HUL-11` and `PDF-HUL-66`) fail both validators.
This tree fails `metadata/extension-schemas-embedded` (6.6.2.3.2) on page-level packets stating
`illustrator:*`, `xmpTPg:HasVisibleTransparency`, `xmpMM:Ingredients` and others that no description in
reach covers; veraPDF fails nothing at 6.6.2.3.2 and fails 6.6.2.3.1-1 on the same properties.

## Reading

Section 6.6.2.3.1 admits a property only in a predefined schema or in an extension schema that complies
with 6.6.2.3.2, and 6.6.2.3.2 requires every extension schema a metadata stream uses to be described in
that stream or the catalog's. A property no description covers breaks both: the first because its schema
is neither kind, the second because the stream uses a schema it never describes. veraPDF keeps 6.6.2.3.2
for the container's own shape and reports the use under 6.6.2.3.1; this tree reports the use under the
subclause that states where a description must be. **Neither misreads**; the faults found are the same.

## Decision

The census pairs the row with veraPDF's 6.6.2.3.1 through `SAME_FAULT` and prints the pairings it made.
The row keeps its citation: 6.6.2.3.2 is the subclause whose sentence the finding states.
