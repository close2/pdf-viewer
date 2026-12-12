# Q2332 — May a PDF/A-2 conversion keep a PDF 2.0 source's associated files, and name a structure's value type itself?

Source: round 2831; ADR 6853 (the file header's groups), ADR 6854 (the extension schemas' groups);
ADRs 1245, 1991, 4718, 4815, 6301; `doc/questions/A48`.
Status: **open** — answered when `A2332-may-a-pdf-a-2-conversion-keep-associated-files-and-name-a-structure-s-value-type.md` exists beside this file.

Two questions, both about the two largest refusals at 2b in round 2817's census. In each the clause
lets the file be written, and only a choice the file does not make stands in the way.

## 1. Associated files in a PDF 2.0 source (22 sources at 2b, all veraPDF fixtures)

The keys are `/AF` in the catalog or in a structure element, and `/AFRelationship` and `/Thumb` in
a file specification. All three are ISO 32000-2's "(PDF 2.0)" keys. ISO 32000-1 does not forbid a
key it does not define, so a file that keeps them still meets ISO 32000-1 (ISO 19005-2 section 5.1),
and a PDF 1.7 reader draws every page the same. What such a reader does not read is that the
attached file is, say, the document's `Source` or `Data`, nor the attachment's thumbnail. The
attached file itself stays wherever the document files it.

- **(a) Keep them as read alike, at no loss.** This is ADR 4775's reading of the namespace keys.
  Cost: the report says nothing is lost, while a PDF 1.7 reader cannot see the relationship.
- **(b) Keep them, at a stated loss**, for instance `associated-file-relationship`, authorised by
  both shipped profiles. This is ADR 4815's reading of a structure type a PDF 1.7 reader cannot
  read: the bytes stay, and the report says what a 1.7 reader cannot read.
- **(c) Refuse, as now.**

**Suggested answer: (b).** It keeps every byte, says what is lost, and follows the nearest decided
case. Thirteen of the 22 then stop on `embedded-file-is-itself-pdfa`, whose subject the
attachment is.

## 2. A structure-valued property no schema describes (22 sources at 2b, 18 of them real files)

`xmpTPg:SwatchGroups` (15 real files), `FontSense:slug` (1),
`Iptc4xmpExt:ArtworkOrObject` (1), `xmpMM:Manifest` (one real, one fixture), `photoshop:History`
holding events (a fixture) and two custom fixtures. Each value is a structure, or an array of them.
ISO 19005-2 section 6.6.2.3.3 has a container describe a custom value type: its name, namespace,
prefix, description, and each field's name, value type and description. ADR 6301 called this a
type "no file states". That is half right. The file does state each field's name and namespace, and
each field's own serialisation shows its value type, exactly as ADR 1245 already reads a simple
property's. What no file states is the **type's name**, and the descriptions. ADR 1245 already fills
descriptions with one fixed sentence.

- **(a) Refuse, as now**, with `undeterminable = "discard"` (cut the property) as the operator's
  route. Cost: 18 real files need an operator's answer before they convert at part 2.
- **(b) Describe the type, naming it after the property** (for example `SwatchGroupsItem`). Its
  fields are the union of every instance's fields, each typed by its serialisation as ADR 1245
  types a property. A field whose own value is a structure is described the same way, one level
  down. Fields in more than one namespace stay refused, since a type has one. The report and
  `xmpMM:History` say the name is the converter's. Cost: a name nothing in the file states, which
  is A48's "fill in an absence". It labels the producer's shape and says nothing about its meaning.
- **(c) Cut the property by default** under a stated loss. Cost: the producer's metadata leaves the
  archive, where (b) keeps it.

**Suggested answer: (b).** The name is a label for a shape the file does state, of the kind ADR
1245's fixed sentences already are. A48's line is about content, and it invents none.

**Meanwhile** both stay refused by their present sentences. Nothing was built on either.
