# 4495 — The glyphs a print paints without a mark are counted by why

Session 2529. Status: **accepted**. ADRs 4477, 4480; ADR 4422 point 3.

## Context

ADR 4477 marks each glyph of an outline font the interpreter fills. ADR 4480 counts the marked
glyphs a run cannot carry, but the glyphs that never entered the table were not counted at all, so
a job's report could not say how much of a page's text left as something other than text.

## Decision

`pdf_render::UnmarkedGlyphs`, counted under `Purpose::Print` alone and carried on
`Interpretation::unmarked_glyphs` and `PrintPage::unmarked_glyphs` (and across the confined protocol,
ADR 4494):

1. **`type3`** — every Type 3 glyph whose description runs (§9.3.6: modes other than 3 and 7); its
   marks are whatever the description paints.
2. **`stroked`** — every glyph of an outline font stroked under modes 1, 2, 5 and 6; in modes 2 and 6
   the fill beside the stroke is marked, and the stroke stays a path.
3. **`clip_only`** — every glyph of an outline font under mode 7, which adds to the clip and paints
   nothing.

Modes 3 (and size zero) paint nothing and are ADR 4341's, not this count's.

## Consequences

The read-back example prints the three counts beside ADR 4480's. A Type 3 glyph as a run over its
own font remains the next step for text from Type 3 fonts.
