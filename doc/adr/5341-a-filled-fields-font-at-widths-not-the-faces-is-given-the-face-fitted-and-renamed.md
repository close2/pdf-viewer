# 5341 — A filled field's font at widths not the face's is given the face fitted and renamed

Session 2642. Status: **accepted**. ADRs 0358, 2262, 2769, 2789, 4989, 5118, 5149;
`doc/questions/A2116`, `doc/questions/A550`; ISO 32000-2 §9.2.4, §9.9 (Table 124), §12.7.4.3;
ISO 14289-1 sections 7.21.4.1 and 7.21.5.

## Context

ADR 5149 gives a filled field's unembedded simple `/DA` font the shipped face it is drawn from,
but only where the font's widths are the face's own advances and the viewer draws the face at no
horizontal scale. Any other such font removed the PDF/UA claim by name (ADR 4989). The owner
answered Q2116 with option 3: embed a copy of the face fitted to the producer's widths, renamed as
this program's own font, so that the claim is kept and the value looks as the window drew it.

ISO 14289-1 section 7.21.5:

> For every font embedded in a conforming file and used for rendering, the glyph width information
> in the font dictionary and in the embedded font program shall be consistent. For ISO 14289,
> 'consistent' is defined to be a difference of no more than 1/1000 unit.

Liberation's licence (`data/standard-fonts/LICENSE_LIBERATION`, SIL OFL 1.1, "with Reserved Font
Name Liberation"): "No Modified Version of the Font Software may use the Reserved Font Name(s)
unless explicit written permission is granted by the corresponding Copyright Holder." The Foxit
faces' licence (`LICENSE_FOXIT`, BSD) reserves no name.

## Decision

1. **One construction, in `pdf-font`.** `pdf_font::fitted` holds what the archive's
   `described.rs` and `fonts.rs` held of ADR 2769's fitting: `outlines` (the writer for the
   program's outline format, `glyf` points or CFF charstrings), `renamed` (the identity records
   the face's licence reserves, A550), `face` (scale, then restate the advances a caller names,
   then rename, then measure the rounding) and `draws_as_written` (the outline proof with its
   `ELEVATION_ROUNDING`). The archive keeps its decisions — whether the profile keeps the fitting,
   which face the window drew, which loss is named — and calls these. Its output is unchanged
   byte for byte: `the_fitting_written_into_a_face_writes_the_bytes_it_wrote_before_it_moved`
   pins the SHA-256 of three conversions taken from the tree before the move.
2. **The field writer uses it.** `for_an_unembedded_font` embeds the face unmodified where every
   shown code's width is the face's advance within 1/1000 em and the viewer draws no scale, as
   before. Otherwise it writes `fitted::face` with the window's `stretch` and, for every glyph a
   shown code reaches, the width the code is laid out at: the program's advances then are the
   dictionary's (section 7.21.5), and its outlines are the window's (ADR 0358's scale). Scaling is
   skipped at a stretch of exactly one (widths wider than the face, which ADR 0358 does not
   expand): only the advances move. `ShippedProgram::program` becomes a `Cow`: borrowed for the
   face, shared by every font of one save that embeds it unmodified; owned for a copy, which is its
   one font's own stream.
3. **What the copy is.** A `glyf` face only — §9.9's `/FontFile2` under a `TrueType` dictionary,
   the font file type the face is. A bare Compact Font Format face is refused as before
   (`fitted::outlines` writes no bare program); so are two shown codes reaching one glyph at two
   widths, since one program states one advance per glyph.
4. **Held to the window, read back.** The written font is serialised and loaded by `LoadedFont`
   as ADR 5149 holds it: no substitute, no stretch, each shown code the same glyph index at the
   bit-identical advance; for a copy, each glyph's outline within the writer's rounding of the
   window's fitted one, and its program advance consistent with the width.
5. **The descriptor a copy is given** where the file wrote none is measured off the copy, so its
   box is the narrowed outlines'.

## What is retired

ADR 5149's sentence "A font whose widths are not the face's — which the viewer draws fitted —
would need the program or the layout changed, and stays the named claim removal (ADR 4989) until
Q2116 is answered" no longer holds for a face drawn from Liberation Sans. The removal
`FieldFontNotEmbedded` remains for a font the viewer draws from a machine's face, from a bare
Compact Font Format face at widths not its own, and for two codes on one glyph at two widths.

## Witnesses

pdf-font: `a_font_the_window_fits_is_given_the_face_fitted_and_renamed` (the identity records read
by `skrifa` name no "Liberation"), `a_font_laid_out_wider_than_the_face_is_given_its_widths_at_the_faces_shapes`,
`two_codes_reaching_one_glyph_at_two_widths_are_refused`,
`a_font_whose_widths_are_not_a_fittable_faces_is_refused`. pdf-model:
`a_typed_value_in_a_da_font_at_widths_not_the_faces_embeds_a_fitted_copy_and_keeps_the_claim`,
and ADR 4989's test now on a Times at widths not the face's. pdf-transform: the byte pin above.
