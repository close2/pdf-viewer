# 4982 — A tile under two device pixels across keeps its tiles

Session 2597. Status: **accepted** (a choice where the standard names no number). ADRs 4837 point
5, 4981; ECMA-388 section 18.7.1.

## Context

ECMA-388 section 18.7.1 lets a consumer average a tile whose width and height are "nearly zero"
into one colour [S11.26], lets implementations differ where one is [O11.21], and asks producers to
"avoid producing such extreme cases" [S11.27]. ADR 4837 left the bound to the building round.

## Decision

`tiles::SMALLEST_TILE` = 2 device pixels, measured as the tile's two altitudes — the
parallelogram's area over each side — through the pattern matrix and the job's transform. A
consumer renders a tile to section 18.7.4's work canvas, which is a sampled picture; a side sampled
by fewer than two pixels cannot hold one change of colour across it (two samples a period), so the
consumer's tile is then no longer the cell and section 18.7.1's averaging is what the reader would
see. Such a glyph keeps the list's tiles, which are the oracle's drawing, and the report names it
`GlyphAsPath::TileUnderTheBound`. The clause gives no number; two is derived from what a tile must
hold, not from any consumer's behaviour.
