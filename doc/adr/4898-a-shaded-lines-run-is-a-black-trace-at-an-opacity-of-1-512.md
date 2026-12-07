# 4898 — A shaded line's run is a black trace at an opacity of 1/512

Session 2586. Status: **accepted**. Replaces ADR 4877's run with no `Fill`; keeps its paths and
its one run per line. ADRs 4747, 4877; ECMA-388 sections 12.1, 14.1, 18.5.

## Context

ADR 4877 painted each shaded glyph as its path and kept the line's text in a run with no `Fill`,
since section 12.1 gives such a run "no visible effect" while the element "supports search and
selection features in viewing consumers". Windows CI run 47801010719 printed `pattern-text.pdf`
with 1 375 of the original's 1 389 inked pixels and `line "Under its own profile" found false`:
Microsoft Print to PDF drops a run with no `Fill`, text and all — the consequence ADR 4877 named.

## Decision

The run is filled `#FF000000` with `Opacity="0.001953125"` (1/512). Section 12.1's `Opacity`
"Defines the uniform transparency of the glyph element", from 0 to 1, and section 18.5 composites
by the painter's model, so a pixel `below` under the run's coverage `c` becomes
`(1 − o·c)·below + o·c·0`: a change of `o·c·below`, at most `o`. At 1/512 that is under half of one
level of 255 (1/510), so no eight-bit pixel moves past its own rounding, and the read-back is within
check 3's level by arithmetic rather than by tolerance. Considered and not taken: a solid run drawn
under the paths, whose anti-aliased fringes show its colour at up to a quarter of the edge's
contrast; a run clipped to nothing, or at opacity 0, which a driver may drop for the reason it drops
a run with no `Fill`.

## Consequences

The printed PDF holds the line as text at an alpha of 1/512, which a text extractor reads as any
text. CI's `pattern-text` row must show `line ... found true` and ink at least half the original's.
If the driver drops this run too, the next statement is an opaque run under the paths, its fringe
bounded by the coverage algebra above, which a question to the owner would weigh against the text.
