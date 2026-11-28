# 3894 — A glyph whose own instructions fail is drawn from its outline, and said

Session 2298. Status: **accepted and built** in `pdf-font` (`loading/drawing.rs`: `Hinting`,
`InstructionsFailed`, `LoadedFont::take_instructions_failed`;
`repair::TRUETYPE_GLYPH_INSTRUCTIONS_FAILED`), `pdf-model` (`content::report_unhinted_glyphs`) and `pdf-archive` (`repairs`). Extends ADR 0727 and ADR 3796. Clauses: ISO 32000-2
§9.6.3, §9.9; ISO 19005-2 and ISO 19005-4 section 5.1.

## Probe

ADR 3796 logs a program whose `fpgm` or `prep` does not start. For one glyph whose own program
fails, the outline path asked `skrifa` for a **lenient** hinted draw (`DrawSettings::hinted(_,
false)`, FreeType's non-pedantic mode), which never returns the error: the interpreter stops at
the failing instruction and hands back the points as far as the program had moved them. So the
fallback the code named — the unhinted outline — was never reached, and the failure was silent.
A fixture whose one glyph's program is `SHPIX` on an empty stack drew, and logged nothing.

## Decision

1. **The draw is pedantic**, so a failing instruction is an error. ISO 32000-2 §9.6.3 defers to the
   TrueType specification, which states no recovery from a failing glyph program; that is a
   silence, and the choice here is ADR 0727's own: the outline `glyf` states, unhinted. Points left
   part-way through a program are neither the program's construction nor the font's statement.
2. **The failure is typed and kept per glyph.** `skrifa`'s `HintingFailed` puts the glyph and the
   interpreter's reason in the font's interpreter cell beside the instance, once per glyph, since
   a glyph's outline is built once per font.
3. **It is said once per font and glyph, after the page, and page one pays nothing per glyph.**
   At the end of a page `report_unhinted_glyphs` asks each font the interpretation loaded for the
   failures not yet handed over (`take_instructions_failed`), which answers without a lock for a
   font outside the hint-reliant family. Where there are any, the page's report names the font
   by its object, the first glyph, the interpreter's reason and the number of glyphs so drawn
   (`Unsupported::Font`), and the program is logged once as
   `font/truetype-glyph-instructions-failed` at the site ADR 3796's class uses, recorded at load.
   Section 5.1 alone reads it: the program crosses as embedded. A first construction asked the
   font of every glyph shown and counted codes per page; the launch gate's counted instructions
   on `opt_demo.pdf`'s first frame rose from inside its band to 3186.155 (band 3118 .. 3183), so
   the question moved to the page's end. A failure is therefore said on the page that first drew
   the glyph, and the count is of glyphs, not codes.

## Consequences

Every glyph of a family font whose program errors where FreeType tolerates it now draws its stated
outline rather than FreeType's partial result; `doc/checks/fixed-documents.toml`'s DFKai-SB page
holds the check that the family's real programs run without error.
