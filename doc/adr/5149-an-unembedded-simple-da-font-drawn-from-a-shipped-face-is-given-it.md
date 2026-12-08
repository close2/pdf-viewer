# 5149 — An unembedded simple `/DA` font drawn from a shipped face at its widths is given that face

Session 2618. Status: **accepted**. ADRs 4989, 5117, 5118, 2146, 2147, 2262, 2278;
`doc/questions/A2096`, `doc/questions/Q2116`; ISO 32000-2 §9.6.2.1 (Table 109), §9.8.1, §9.9
(Table 124), §12.7.4.3; ISO 14289-1 sections 7.21.4.1 and 7.21.5.

## Context

ADR 5118 embeds the shipped face for a filled field's `/DA` font only where the font is one of the
fourteen stated by name alone. Two other unembedded fonts are drawn by the viewer from the same
shipped faces and still removed the PDF/UA claim (record 2614, left 1): a simple font outside the
fourteen stated without a descriptor (`/Arial` alone), and a font whose descriptor names no program.
A2096 answered for "a filled field's unembedded font", the face embedded with "its widths the
face's"; it did not limit the answer to the fourteen.

## Decision

`pdf_font::shipped_program::for_an_unembedded_font` replaces `for_a_standard_font` and takes all
three shapes, each under the same conditions: a `Type1`, `MMType1` or `TrueType` dictionary with a
`/BaseFont` name and no program; drawn by the viewer from the shipped face itself
(`substitute_program`), **not fitted** to the file's widths (`stretch` exactly one); and every shown
code reaching a glyph of the face whose advance is within a thousandth of an em of the width it is
laid out at (ADR 5117's bound, ISO 14289-1 section 7.21.5's "consistent").

- **No descriptor** (the fourteen, or any other name): a descriptor measured off the face under the
  file's own `/BaseFont` (Table 120's `FontName`), and `/FirstChar`, `/LastChar`, `/Widths` at the
  laid-out advances where the file stated none (Table 109 makes the four required outside the
  fourteen; stating them writes down what the save's own §12.7.4.3 layout already used).
- **A descriptor without a program** (§9.8.1): the file's own descriptor receives the face, as the
  archive's ADR 2147 does — its references resolved, Table 124's keys and `/CharSet`, `/CIDSet` taken
  out, and under a `TrueType` dictionary the Nonsymbolic flags ADR 2278 reads. The file's `/Widths`
  stay; they are the face's advances or the font is refused.

The dictionary's kind and encoding are restated as Table 124 requires (ADRs 2146, 2147). Before the
save writes anything, the font as it would be written is serialised into a file of its own and read
back by `LoadedFont`: no substitute, no stretch, and for every shown code the same glyph index of
the same program at the bit-identical advance. A font failing that is refused (`DrawnDifferently`).

Nothing is invented: the new font object lives only in the appearance the save wrote, whose every
mark §12.7.4.3 already placed with this face at these advances; the producer's font object is
untouched. A font whose widths are not the face's — which the viewer draws fitted — would need the
program or the layout changed, and stays the named claim removal (ADR 4989) until Q2116 is answered.
A font the viewer draws from a machine's face stays the removal too.

## Witnesses

pdf-font: `a_font_outside_the_fourteen_stated_by_name_alone_is_given_the_face_it_is_drawn_from`,
`a_described_font_whose_widths_are_the_faces_keeps_its_descriptor_and_widths`,
`a_font_whose_widths_are_not_the_faces_is_refused`. pdf-model:
`a_typed_value_in_a_da_font_outside_the_fourteen_embeds_the_face_it_is_drawn_from`,
`a_typed_value_in_a_described_da_font_at_the_faces_widths_keeps_the_claim`, and ADR 4989's test now
on a described Arial at widths that are not the face's. veraPDF 1.30.3, UA-1, on
`PDFUA-Ref-2-10_Form` with its `/DR` Helvetica restated as `/Arial` alone and as a described
`TrueType` Arial, each with `example.text.text` filled: compliant, 106 rules, none failed.
