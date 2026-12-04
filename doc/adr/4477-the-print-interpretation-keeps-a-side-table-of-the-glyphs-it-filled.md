# 4477 — The print interpretation keeps a side table of the glyphs it filled

Session 2527. Status: **accepted**. Builds ADR 4422 point 2; ADRs 4340, 4341.

## Context

ADR 4422 point 2 asked for a provenance side table so that a print job can write a glyph fill as a
glyph: its font, its glyph and its text. The display list cannot say which fill is a glyph, and
should not: a rasteriser has no use for it. The interpreter also moves commands after it pushes
them — §11.7.4's implicit groups and §11.7.4.4's knockout pairs wrap a glyph's parts — so an index
taken at the push may name another command by the time the list is finished.

## Decision

1. `pdf_render::GlyphMark` holds, for each glyph of an outline font the interpreter **filled**, the
   outline `Arc` the fill shares, the fill's transform, the font program's identity, the character
   code, the advance in ems and the code's §9.10.2 readback. `Interpretation::glyph_marks` holds
   them in fill order, carried through a checkpoint like the text layer.
2. They are recorded under `Purpose::Print` alone (`Interpreter::note_glyph_mark`, out of line and
   `#[cold]`), so a page for the screen pays one comparison per filled glyph and allocates nothing.
3. A consumer matches a mark to its fill by the outline's pointer and the transform's bits. A fill
   it cannot match stays what it was, so a mark lost to a later regrouping costs text and never a
   mark on paper.
4. `viewer_core::PrintPage::glyphs` hands the table to a host. The confined protocol does not carry
   it yet; a confined print job writes its glyphs as paths until it does.

## Consequences

- The font identity is the program's address, valid within an interpretation. Two pages may give
  one font two identities, or one address to two fonts; the font builder compares outlines, so the
  second case cannot put a wrong outline under a code (ADR 4478).
- Type 3 glyphs are not in the table: their descriptions are commands, and ADR 4422 point 3 keeps
  them so.
