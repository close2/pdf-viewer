# 4580 — A widget whose field states `/TU` is described, as ISO 14289-1 section 7.18.1 reads

Session 2543. Status: **accepted**, built. Context: ISO 14289-1 section 7.18.1 and its
corrigendum note; ISO 32000-1 and ISO 32000-2 §14.9.3; §12.7.4.1.

## Context

`pdfua::check` read part 1 section 7.18.1's "Any annotation that does not have a Contents key in
its dictionary shall have an alternative description as required in ISO 32000-1:2008, 14.9.3" as
`/Contents` or the element's `/Alt`. Ten inputs veraPDF reads as meeting part 1 — the reference
suite's form, the techniques' tab-order sample and eight veraPDF corpus files — were read as
`AnnotationUndescribed`, each over a widget whose field states `/TU`. §14.9.3, the clause section
7.18.1 points to, names that entry: "An alternative name may be specified for an interactive form
field ... This alternative name, if provided, shall be specified using the TU entry of the field
dictionary", and the part's own list of corrections says 7.18.1's fourth paragraph was clarified
for widget annotations. Our reading was too narrow; veraPDF's agrees with the clause.

## Decision

A widget is described where its field states a non-empty `/TU`: the widget itself where it is
merged with its field (it states `/T`), else its `/Parent`. `/TU` is not inheritable (Table 226),
so no further ancestor is read.
