# 5061 — A glyph only stroked prints its text as a trace beside its stroke

Session 2607. Status: **accepted**. Retires ADR 4495 point 2; extends ADRs 4422, 4898 and 5045.
ISO 32000-2 §9.3.6 (Table 104); ECMA-388 sections 12.1 and 18.5.

## Context

§9.3.6's Table 104 gives mode 1 "Stroke text" and mode 5 "Stroke text and add to path for
clipping": neither fills. ADR 4422 marks a glyph by its fill, so a glyph only stroked entered no
side table, ADR 4495 counted it (`UnmarkedGlyphs::stroked`), and a printed page read back with no
text where the line was. The owner: a viewer that "just omitted text of input fields ... should
never happen".

## Decision

1. **The mark names the stroke.** `GlyphMark::stroke` is the user-space path the glyph's stroke
   strokes — the very `Arc` its `Command::Stroke`, or its tiled stroke's `TiledFill` (ADR 5045),
   shares — and `GlyphMark::filled` says whether the mode also fills. Every glyph of an outline font
   that a mode paints is marked under `Purpose::Print`; `UnmarkedGlyphs::stroked` is removed, and
   the confined protocol carries both fields (ADR 5046's riders intern the outline no command fills).
2. **The writer states the text once.** Where a run takes the glyph's fill (modes 2 and 6), the
   stroke states nothing more. Otherwise the stroke is written as the path it was and the glyph
   joins a trace run, black at 1/512 (ADR 4898), placed by the mark's outline and transform as a
   fill's would be: beside an untiled stroke, beside a tiled stroke written under its brush, and —
   for a stroke inside a region the oracle draws or one that kept its tiles — at the end of the
   page, inside the clip its stroke was drawn in (a trace moves no eight-bit pixel, so where it
   lies in the order is no part of what the page shows).

## Consequences

`viewer-core`'s `print_stroked_text` (modes 1, 5, 2 and 6; solid, shading and tiling; five failed
with the writer's route planted off), `print-windows`' `stroked-text` dry run and CI row (`found
true`), and the confined round trip in `viewer-confined`'s `confined.rs`.
