# 6854 — The extension schema refusals grouped by property, and the type's name taken to the owner

Session 2831. Status: **accepted**. Context: ADRs 1245 (the container), 1991 (the 2005 edition),
2318, 6301 (whose reading of this row this narrows); round 2817's census; `doc/questions/A48`,
`doc/questions/Q2332` item 2. Clauses: ISO 19005-2 sections 6.6.2.3.2 and 6.6.2.3.3 (paraphrased,
ADR 0187). Nothing in the code changes.

## Context

At 2b, `metadata/extension-schemas-embedded` refused 23 sources in round 2817's census, 19 of them
on this row alone. A census report names no property, so each source's packet was read again with
an XML walk kept in the round's scratch. 22 of the 23 stop on one sentence: a property in a schema
the packet describes nowhere holds a structure. The 23rd stops on "no requirement this document
failed asked for this construction". That is another row's refusal, reported here.

## The groups

| property | value | sources |
|---|---|---|
| `xmpTPg:SwatchGroups` | an array of structures in `xmpG` | 15 real files (12 JHOVE error samples, 3 PDFBox) |
| `FontSense:slug` | an array of structures | 1 real (one more also holds `SwatchGroups`) |
| `Iptc4xmpExt:ArtworkOrObject` | an array of structures | 1 real |
| `xmpMM:Manifest` | an array of `stMfs` structures | 1 real, 1 veraPDF fixture |
| `photoshop:History` | an array of `stEvt` structures | 1 veraPDF fixture |
| a custom property | a structure | 2 veraPDF fixtures |

None of the 2005 edition's predefined structure types fits any of these. `SwatchGroups`'s fields are
in `Colorant`'s namespace but are not `Colorant`'s fields, and `ManifestItem` is not one of that
edition's types. So no value type can be named from the standard either.

## Decision

**Refused, still, until Q2332 item 2 is answered.** Section 6.6.2.3.3 lets a container describe a
custom value type by name, namespace, prefix, description and fields. ADR 6301 said those fields
were in no file. In fact every instance states each field's name and namespace, and each field's
serialisation shows its value type, as ADR 1245 already reads a simple property's. What no file
states is the type's **name**. Writing one is the absence `doc/questions/A48` forbids filling on
this converter's own authority. So the question goes to the owner, with a name derived from the
property as the suggested answer, and nothing is built. `undeterminable = "discard"` stays the
operator's route.

`photoshop:History` is a property the 2005 edition defines, with a text value. Its fixture holds
events, which is a value its own schema does not define. That is
`metadata/properties-use-known-schemas`'s subject, and why the extension row also names it is to be
read when Q2332 is answered.
