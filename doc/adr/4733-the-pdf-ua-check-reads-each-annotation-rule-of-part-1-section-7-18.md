# 4733 — The PDF/UA check reads each annotation rule of part 1 section 7.18

Session 2564. Status: **accepted**. ISO 14289-1 sections 7.11, 7.18.1, 7.18.2, 7.18.4, 7.18.5,
7.18.6.2, 7.18.8; ISO 32000-1:2008 14.8.4.4.2, 14.8.4.4.3, Table 340, 13.2.4.2 Table 274.

## Context

Record 2557 left fourteen veraPDF corpus inputs under 7.18.x that veraPDF fails and our check passed:
`pdfua::annotations` read only 7.18.1's filing and description and 7.18.3's tab order.

## Decision

`pdfua::annotations` reads, for part 1, every annotation 7.18.1's first sentence does not exempt:

| sentence | read | `Unmet` |
|---|---|---|
| 7.18.1 with 14.8.4.4.3, "Annotation elements shall be used for all types of annotations other than links … and forms"; 7.18.4, a widget "nested within a Form tag"; 7.18.5, "tagged according to … Link Element" | the element its `/StructParent` files it under, after role mapping, is `Annot`, `Form` or `Link` by subtype | `AnnotationElement` |
| 7.18.1, "shall have an alternative description" where there is no `/Contents` key | an `/Alt` that is an empty string describes nothing | `AnnotationUndescribed` |
| 7.18.5, "an alternate description via their Contents key" | a link's `/Contents` is a non-empty string | `LinkUndescribed` |
| 7.18.2, "Annotations of subtype TrapNet shall not be permitted" | any `TrapNet` | `TrapNet` |
| 7.18.6.2, "the optional CT and Alt keys … are required" | each media clip data dictionary the annotation's `/A`, `/AA` and `/Next` actions play, through `/R`, `/C` and a section's `/D` | `MediaClip` |
| 7.18.8, "considered Incidental Artifacts, as if they are hidden page elements" | a `PrinterMark` an element files is in the tree; one outside it is bound by nothing else in 7.18 | `PrinterMarkTagged` |

**7.18.1's first sentence is read as covering all of 7.18.** "The requirements of this clause shall
not apply to annotations whose hidden flag is set or whose rectangle is outside the CropBox or whose
Subtype is Popup" opens 7.18's general subclause, and "this clause" is 7.18; so a hidden `TrapNet` is
not refused.

**Where a sentence asks for a key, the key is what is asked.** Three corpus inputs stay for it,
recorded as disagreements taken to the clause (principle 5): `7.18.1-t02-fail-c` states `/Contents ()`,
and 7.18.1 asks a description only of an annotation "that does not have a Contents key";
`7.18.7-t01-fail-c`/`-d` state an empty `/F` or `/UF`, and 7.11 asks that the specification "contain
the F and UF keys"; `7.18.6.2-t02-fail-b` states `/Alt [() ()]`, and 7.18.6.2 asks the `Alt` key.
veraPDF reads each as asking a non-empty value. Where the sentence asks for a description — 7.18.1's
"alternative description", 7.18.5's "alternate description" — an empty string is none.
