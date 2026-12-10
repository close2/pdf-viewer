# Q2229 — Is a one-item array the value of its item, where the schema defines a simple value?

Source: round 2728 (ADR 6029).
Status: **open** — answered when `A2229-is-a-one-item-array-the-value-of-its-item-where-the-schema-defines-a-simple-value.md` exists beside this file.

## What was found

The converter's largest authorise-only class is `metadata/properties-use-known-schemas`, ISO
19005-2 section 6.6.2.3.1. After ADR 6029, its largest remaining shape is a property whose schema
defines a simple value, stated as an array of one item. Old Acrobat packets write
`<xapMM:VersionID><rdf:Seq><rdf:li>1</rdf:li></rdf:Seq></xapMM:VersionID>`, and the Media
Management schema defines `VersionID` as text. Conversions refused only on this shape: 231
sources at PDF/A-2, 12 of them real files (govdocs1, JHOVE, PDFBox), the rest veraPDF fixtures.
Today the conversion refuses unless `--authorise metadata-property` is given; then the property
is removed and named in the report and in `xmpMM:History`.

## Why it needs the owner

The restatement would write `<xapMM:VersionID>1</xapMM:VersionID>`. The item's text crosses
unchanged; what goes is the array around it. ADRs 4610 and 6029 restate between `rdf:Bag` and
`rdf:Seq` because ISO 16684-1 section 6.3 defines the difference between them as order alone.
Nothing this tree holds defines the difference between an array of one and a simple value: section
6.2 makes them two forms. So the restatement is a choice of form no clause makes, which is
`doc/pdf-a-conversion-limits.md` section 3.9's first route, closed by `A48`'s line. Opening it is
a reading of what "the same value" means, and that is the owner's.

## Recommendation

Keep the refusal. `remedy = "preserve"` already keeps the producer's packet whole on an appended
page, so no conversion has to lose the value. If the owner answers yes, the change is one more
restatement beside ADR 6029's, limited to an array of exactly one simple item: an array of two
has no single value to become.

## What the tree does meanwhile

Refuses, naming each property, its namespace and the value stated. The inverse shape (a simple
value where the schema defines an array or a language alternative) is not asked: it would state a
count or an `x-default` item the producer never wrote, which fills an absence (ADR 6029).
