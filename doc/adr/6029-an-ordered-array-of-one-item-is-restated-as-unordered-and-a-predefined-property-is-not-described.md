# 6029 — An ordered array of one item is restated as unordered, and a predefined property is not described

Session 2728. Status: **accepted**, built. Context: ISO 19005-2 section 6.6.2.3.1 to 6.6.2.3.3,
ISO 19005-4 section 6.7.2; ISO 16684-1 sections 6.2 and 6.3; `doc/pdf-a-conversion-limits.md`
section 3.9; ADRs 1245, 1269, 2632, 3339, 4610, 4717, 5974; `doc/questions/A48`; Q2229.

## Context

ADR 5974 found 2 632 conversions over both corpora that refuse nothing outright and stop only at a
loss nobody authorised. The largest class is `metadata/properties-use-known-schemas`, alone at 463
sources (469 refused over it), at part 2 only: no part 4 target is refused over it. The round was
asked whether the standard admits an answer that loses nothing, a property *described* in an
embedded extension schema rather than dropped.

## The census

Each of the 463 was converted with `--authorise metadata-property --report=json` and every removed
property read back from the report. **Every one is a predefined schema's property** (Dublin Core,
XMP Basic, Media Management, EXIF, TIFF, Photoshop, Camera Raw, Dynamic Media) stated in a value
form its schema does not define. None is in a namespace no schema defines; those go through
`metadata/extension-schemas-embedded` and are described already (ADRs 1245, 3339). 442 of the 463
are veraPDF fixtures; 21 are real files, in two producer patterns: old Acrobat packets stating
`xapMM:VersionID` and `dc:subject` each as an `rdf:Seq` of one item (12), and packets stating
`dc:creator`, `dc:title` and `dc:description` as simple values (8).

## Decision

**A predefined property is not described in an extension schema.** Section 6.6.2.3.1 admits a
property that uses a predefined schema or an extension schema meeting section 6.6.2.3.2, and the
container is for extension schemas. A container naming the Dublin Core namespace would describe a
predefined schema as an extension and give one property two definitions that disagree. This tree's
validator judges a predefined property against its predefined type whatever a container says
(`judge_against_schema`), so the route would not even pass it. Section 3.9's second route stays
closed, for the reason it gave. The value type *is* derivable from what the producer wrote; the
objection is the namespace, not the type.

**An ordered array of at most one item, where the schema defines an unordered array, is restated.**
ISO 16684-1 section 6.3 says an unordered array has no meaning or constraint in the order of its
items. An ordered array differs from it only by stating that order, and one item, or none, has no
order to state. So the two state the same value: ADR 4610's argument the other way.
`pdf_model::xmp::seq_as_bag` renames the array's element in its two tags. The converter calls it
only where every statement of the property is an `rdf:Seq` of simple values holding one item or
none, and keeps the result only where the read-back puts the property inside its schema. Where
that is every misused property, the row is `Decision::Mechanical(Rewrite::OneItemArrayUnordered)`
and needs no authorisation. An ordered array of two keeps the removal: the unordered array would
say its stated order means nothing.

**The rest of the class keeps its loss**, and the argument is section 3.9's first route.

- *A one-item array where the schema defines a simple value* (`xapMM:VersionID` stated as a
  sequence of `1`; 231 sources, 12 real, with this ADR's restatement): ISO 16684-1 section 6.2
  makes a simple value and an array two forms of value, and no clause this tree holds says an array
  of one item is the value of its item. Dropping the array is choosing a form. Whether that choice
  is permitted is the owner's (Q2229).
- *A simple value where the schema defines an array or a language alternative* (`dc:creator` as
  text; 41 sources, 8 real): the restatement would state a count (one creator) or an `x-default`
  item the producer never wrote. That fills an absence, which `A48` forbids.
- *A value outside its lexical type* (an integer written `8.0` or `256/1`, `false` for `False`, a
  date with a space): veraPDF fixtures. Several name the same number or truth value; they are the
  next candidates by ADR 4717's argument, not built here.

`remedy = "preserve"` with the packet on an appended page stays the route that loses nothing for
every source in the class.

## Consequences

- Sources moved from refused to written, unauthorised: the census's figure is in the round record
  (2728). Each output was judged by this tree's validator and by veraPDF.
- `Rewrite::OneItemArrayUnordered`, report name `one-item-array-unordered`; the report's
  `restated_metadata_properties` lists each property restated with the producer's value.
- The test `an_ordered_subject_of_one_is_restated_as_unordered_and_nothing_is_lost` failed first:
  without the restatement the row was `Unauthorised`.
