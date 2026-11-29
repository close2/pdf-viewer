# 3963 — A removed glyph drawn in a pattern colour enters the pattern as a path does

Session 2348. Status: **accepted**. Context: ADRs 3946, 1363; review 2324 finding D01;
ISO 32000-2 §8.7.3.1, §9.3.6, §12.5.6.23.

## The decision

The walk tracks §9.3.6's text rendering mode (`Tr`) with the rest of the text state, saved and
restored with it. When a string's codes are removed, the union of their marks' boxes is answered
as a painted path's box is. In a mode that fills (0, 2, 4, 6) with a pattern as the nonstroking
colour, and in a mode that strokes (1, 2, 5, 6) with a pattern as the stroking colour (the box
widened by the line's reach), `pattern_admits_a_cut` is called. A tiling pattern's cell is entered
at the tiles the glyphs and the region meet (ADR 3946), and a shading pattern's located data is
destroyed (ADR 1363). The refusals `tiling.rs` gives now say "marks painted in the tiling pattern",
which covers both a path and a glyph.

## Why

A glyph filled with a pattern shows the cell over its own area. Removing the code removes that
area from the page, but the cell is a stream of its own and still holds the marks. Left there they
are hidden by the removal, which is the clip §12.5.6.23 forbids. Modes 3 and 7 paint nothing, so
they enter nothing.
