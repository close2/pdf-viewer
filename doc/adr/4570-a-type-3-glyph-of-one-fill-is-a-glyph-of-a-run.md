# 4570 — A Type 3 glyph whose description paints one fill is a glyph of a run

Session 2542. Status: **accepted**. Builds ADR 4495's "next step for text from Type 3 fonts" and
record 2531's left item; ADRs 4422, 4477, 4478, 4480.

## Context

§9.6.4 runs a Type 3 glyph's description as a content stream, so its marks are whatever it
paints, and ADR 4495 counted every one as unmarked: a Type 3 line reached the printer as paths, its
text gone. A rebuilt font (ADR 4478) holds an outline as Type 2 charstrings filled by the nonzero
rule in one colour, so it can carry exactly what one nonzero solid fill draws, and nothing else.

## Decision

1. Under `Purpose::Print`, a Type 3 glyph shown from page or form content (not from inside another
   glyph's description) whose description added **exactly one command, a `Fill`**, to the list is
   marked: the mark's outline is that fill's `Arc<Path>` and its transform the fill's own. Glyph
   space is thereby the description's own coordinates — `FontMatrix` and any `cm` of the
   description lie in the transform — and the mark changes nothing the list draws.
2. Whether the fill is one a font can hold — solid paint, the nonzero rule, no soft mask, an
   outline `font::carried` takes — is `runs`' question of every mark alike (ADR 4480); a glyph that
   fails it stays its path and is counted by reason there.
3. The test is the list, not the operators. `d1` with no colour operator and no image is what the
   brief named; it is neither necessary (a `d0` glyph painting one fill in its own colour is one
   solid fill, which a run draws in that colour exactly) nor sufficient (a `d1` glyph of two fills,
   a stroke, a clip or a nested glyph is not one fill, and two overlapping nonzero fills are not
   the one nonzero fill of their union). One fill is the condition under which the run is the same
   drawing by construction.
4. The mark's advance is §9.6.5's width carried into the path's units along their x axis, for
   `hmtx` only; every run states its advances from the list (ADR 4479).
5. A fill already named — an outline-font glyph a description showed — is not named twice, and
   such a description stays counted as an unmarked Type 3 glyph.

## Rejected: a description of more than one command as a shared `Canvas` resource

ECMA-388 section 14.2 lets a resource dictionary hold a `<Canvas>`, but a `<Canvas>` resource is
drawn only through a `VisualBrush`'s `Visual` (section 13.3.1, "resource reference to a `<Path>`,
`<Glyphs>`, or `<Canvas>` element defined in a resource dictionary"): each occurrence would be a
path filled with a brush tile mapped from `Viewbox` to `Viewport`. A brush is a fill, and nothing in
section 13 stops a consumer rasterising its tile before mapping it — the vector drawing this writer
exists to send (RFC 0017 section 0) would become a consumer's choice. And the description's
commands carry the list's transforms, not the glyph's, so sharing one `Canvas` across placements
needs each command's transform relative to the placement, an inverse the list does not hold
exactly. The geometry is already shared: each path a description paints twice is one
`PathGeometry` resource, keyed by its content (ADR 4422). Such a glyph stays its paths, carries no
text, and is counted (`UnmarkedGlyphs::type3`).

## Tests

`print-windows` `a_type_3_glyph_of_one_fill_prints_as_text_and_one_of_two_as_paths` (fixture
`type3_text`, which `print_fixtures` writes for CI's printed check; planted: marks off, the read
text is empty); `print-job` `a_type_3_glyph_in_thousandths_crosses_as_a_run` (outline and
placement bit for bit, drawing within check 3's bound at a linear part of 0.03).
