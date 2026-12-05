# 4578 — A form XObject's `/StructParents` is restated in the output's parent tree, as a page's is

Session 2543. Status: **accepted**, built. Context: ADR 0831 (a key naming nothing is worse than
none); ADR 0834 (the structure carry); ISO 32000-2 §14.7.5.4 and Table 359; ISO 14289-1 section
7.1.

## Context

Table 359 puts `/StructParents` on "all content streams containing marked-content sequences that
are structural content items", and Table 97 names the form XObject's own. The carry restated a
page's key and an object's `/StructParent`, but a form XObject crossed with its source key, which
in the output names another entry or none. veraPDF failed rule 7.1-3 ("Content shall be marked as
Artifact or tagged as real content") on the split, rotation and merge of the corpus's
`7.20-t02-pass-a.pdf`, whose one figure is drawn inside a form.

## Decision

`structure::struct_parents` names a form XObject's key; the closure walks of `split` and `merge`
rebuild such a stream's dictionary (its data stays the source's `Arc`), and
`Carry::stream_key` gives it a fresh key whose value is carried as a page's is — the array at its
own length, each member mapped to the kept element or §7.3.9's null. Where no member names a kept
element, no `/StructParents` is written (ADR 0831). Only a `/Subtype /Form` stream is asked;
a page's key stays the carry's own.
