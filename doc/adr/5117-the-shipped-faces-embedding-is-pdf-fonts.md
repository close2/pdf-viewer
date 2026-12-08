# 5117 — The shipped face's embedding is `pdf-font`'s

Session 2614. Status: **accepted**. ADRs 2146, 1425, 4989, 5118; `doc/questions/A47`,
`doc/questions/A2096`; ISO 32000-2 §9.6.2.1, §9.6.2.2, §9.6.3, §9.8.1, §9.9.

## Context

A47's construction — one of the fourteen stated by name alone given the face the viewer draws it
from, a descriptor measured off that face, the widths it is laid out at, and an encoding restated
where the dictionary becomes a `TrueType` one — lived in `pdf-transform`'s
`archive::fonts::described`. A2096 asks the save that fills a field of a PDF/UA document to embed
the same face, and that save is `pdf-model`'s, below `pdf-transform` (and below `pdf-archive`, which
`pdf-transform` reads its Table 124 rows from).

## Decision

The parts of the construction that read a font and write its description move to a new module,
`pdf_font::shipped_program`: `Measured` (Table 120's numbers read off the face's program),
`postscript_name`, `restated_encoding`, `truetype_encoding` and `state_widths`, unchanged in their
arithmetic; and one composite, `for_a_standard_font`, which answers the descriptor, the dictionary's
new entries, the program and Table 124's key for a `Type1` font naming one of the fourteen with
neither descriptor nor `/Widths`, refusing by name a font the viewer draws from another face or
whose face disagrees with a shown code's width by more than a thousandth of an em.

`pdf-font` and not `pdf-model`, by layer: every input — the shipped face and its code table, the
loaded font's advances and glyph names, the encodings — is what `pdf-font` already reads a font
dictionary into, and nothing in the construction knows a form, an annotation or a page. Placed in
`pdf-model` it would serve the save, and `pdf-transform` would reach up past `pdf-archive` into the
object model for font arithmetic. ADR 1425 keeps the dictionaries around a *machine's* face in
`pdf-model` because there the layout writer decides the CID structure; here the dictionary is a
restatement of the document's own, a reading of §9.6 and §9.8 alone. No dependency is added. The
measurement's exact glyph extents were `kurbo`'s; `pdf-font` links into the document process, where
`kurbo` would bring four packages with `unsafe` that `doc/stack.md` does not account (ADR 4260), so
the pen follows each segment's height itself — endpoints, and the interior roots of a curve's
derivative — and measures all fourteen faces to the same `f32` as before.

What only a conversion asks stays in `pdf-transform`: the proof that the written font draws what the
viewer drew, the losses and the report, the program stream shared across fonts, and the restatement
of a descriptor the file wrote. The archive calls the moved functions where it called its own.

## Consequences

The archive's outputs over the veraPDF corpus files naming a standard font and the PDF/UA reference
suite are byte-identical before and after (record 2614). Table 124's two rows the fourteen use are
stated in `pdf-font` for the save; the archive still asks `pdf_archive::table_124_rows`.
