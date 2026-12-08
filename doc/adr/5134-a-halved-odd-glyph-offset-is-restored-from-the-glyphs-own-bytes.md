# 5134 — A halved odd glyph offset is restored from the glyphs' own bytes

Status: **accepted and built** (`pdf_font::sfnt::repaired_loca_floor`, repair class
`font/sfnt-loca-floor`). ISO 32000-2 §9.9 Table 124; ADRs 3565, 3569, 5109.

## Context

Round 2613 left `prawn-972-1.pdf`, `prawn-972-2.zip-2.pdf`, `prawn-972-3.pdf` and
`pdfkit-814-0.pdf` reporting glyphs the evaluator refuses, and found that FreeType refuses the same
glyphs. Their `TrueType` subsets pack the glyphs end to end with no padding, so some glyphs begin at
odd offsets, and store `loca` in the short form, which holds each offset divided by two and so can
state only even ones. Each odd offset was halved and rounded down: glyph 5 of the `pdfkit` subset
begins at byte 1645 and `loca` reads back 1644. Read one byte early, the glyph's header is the
previous glyph's last byte and its own first, and the glyph draws nothing.

## Decision

A short offset loses one bit: glyph `i` begins at `2 × loca[i]` or one byte after. **A `glyf` entry
is self-describing** — the argument of `repaired_loca_order` — so where glyphs are packed, each
begins where the one before it ends by its own bytes. `repaired_loca_floor` walks that way from
glyph 0 and accepts the walk only if every one of the `numGlyphs + 1` starts it reaches is the
stated one or one past it, every glyph reads, the end lies inside `glyf`, and at least one start is
odd. It then writes a long `loca` of the derived offsets and sets `indexToLocFormat` to 1. A table
padded to even starts leaves the walk at its first pad byte; a packed table with no odd start is
already right. Both are left as written. The repair is logged as `font/sfnt-loca-floor` (ADR 3565)
and mapped in `pdf-archive` beside the other `loca` repairs; the converter writes the program as
read (ADR 3569).

The check is strong: an arbitrary table satisfies "each start within one byte of the stated one,
for every glyph" by accident only if every glyph's self-described length happens to fit, which is
the property a misread table loses at its first wrong byte.

## Consequences

- The three programs in the four documents read with every glyph whole; the round's record has
  the witnesses and the survey before and after.
- FreeType-based references still refuse these glyphs. That is a disagreement with a reference
  over a malformed program, and the derivation is from the file's own bytes, not from them.
- A well-formed short-`loca` font costs a walk to its first pad byte; one packed with only even
  lengths costs one pass over `glyf`.

## What would change this

A program whose walk passes and whose glyphs a reference draws differently would be read against
the glyph table's own definition of an entry, not matched to the reference.
