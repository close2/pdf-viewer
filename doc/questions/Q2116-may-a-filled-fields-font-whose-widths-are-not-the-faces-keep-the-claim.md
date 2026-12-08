# Q2116 — May a filled field's `/DA` font whose widths are not the shipped face's keep the PDF/UA claim?

Asked by round 2618 (ADR 5149). Nothing is blocked: the tree removes the claim by name until an
answer says otherwise.

## The situation

A person fills a field of a document claiming PDF/UA. The `/DA` font from `/DR` embeds no program,
and states `/Widths` (with or without a descriptor) that are not the advances of the shipped face
the viewer draws it from — a condensed or monospaced font, say, drawn from Liberation Sans. The
window draws the face *fitted*: each glyph scaled horizontally to the producer's width (ADR 2262's
`stretch`). ADR 5149 embeds the shipped face only where the widths are the face's own, because ISO
14289-1 section 7.21.5 wants the program and the dictionary's widths consistent and the face's
licence reserves its name for an unmodified program. So this font still removes the claim, naming
"a field's value was written in its default appearance's font, which is not embedded".

## The question

1. Keep the stated loss (what is built).
2. Embed the face unmodified and lay the value out at the face's own advances, the new font object
   stating them as `/Widths`: the claim is kept, and the value's glyphs sit where the face's own
   metrics put them, not where the producer's widths put them (as the archive's printing profile
   does under A566, there named the loss `substitute-stretch`).
3. Embed a copy of the face fitted to the producer's widths (the archive's fitting written into the
   program, ADR 2262): the claim is kept and the value looks as the window drew it, but the program
   is modified, so it is named as this program's own and not as the face; the construction would
   move from `pdf-transform` to `pdf-font` (a round of its own).

Recommended: 3 — it keeps both the producer's widths and what the reader saw, and the archive has
built the fitting once already; 2 is the smaller build if a visible respacing is acceptable.
