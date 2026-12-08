# 5118 — A filled field's standard `/DA` font is given the shipped face

Session 2614. Status: **accepted**. ADRs 4989, 5117, 4346, 3953; `doc/questions/A2096`,
`doc/questions/A47`; ISO 32000-2 §12.7.4.3, §9.6.2.2, §9.9, §7.5.6; ISO 14289-1 sections 7.21.4.1,
7.21.5 and 7.21.6.

## Context

ADR 4989 removed a document's PDF/UA claim, by name, when a filled field's value was shown in a
`/DA` font from `/DR` that embeds no program. The owner answered Q2096 with option 2: embed the
shipped face as that font's program in the appearance's own resources, as the PDF/A conversion does
under A47, and keep the claim.

## Decision

Where the document claims a part of ISO 14289, each appearance stream the save writes for a field
(`/N`, and `/R` and `/D` where it rebuilds them) is read for the fonts its text is shown in and the
single-byte codes shown in each. A shown font with no descriptor goes to
`pdf_font::shipped_program::for_a_standard_font` (ADR 5117); where it answers, the save writes a
**new font object beside the producer's** — the producer's dictionary with the answer's entries and
a descriptor naming the program — and the appearance's own `/Resources /Font` names it under the
same resource name. The producer's font object, and every other appearance naming it, is untouched:
§12.7.4.3 builds the resources from `/DR`, and the face the viewer drew is now carried with them.
One save writes each producer's font once and each face's program once.

Gated on the claim, because the claim is what the program is for; a document claiming nothing is
saved as it was. A font the construction refuses — not one of the fourteen named alone, drawn from a
machine's face, or a shown code whose face advance is not its laid-out width — is left as the
producer named it, and ADR 4989's check removes the claim naming it. The save is still §7.5.6's
incremental update, and `pdf_syntax::Document` is not changed.

## Witnesses

`pdfua::tests::a_typed_value_in_a_standard_da_font_embeds_the_shipped_face_and_keeps_the_claim`:
the claim kept, the producer's font without a descriptor, the appearance naming a `TrueType` font
whose `/FontFile2` decodes to the shipped face byte for byte, and the embedded font read back with
no substitute at the producer's advances and glyphs. ADR 4989's test now names `/Arial`. veraPDF
1.30.3 on `PDFUA-Ref-2-10_Form` with `example.text.text` filled: identified as UA-1, and the UA-1
profile passes, 106 rules, none failed.
