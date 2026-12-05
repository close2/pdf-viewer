# 4550 — The rebuilt font's `CFF ` table states the `head` table's units per em

Session 2538. Status: **accepted**. Corrects ADR 4422's font; tightens its reader.

## Context

Once Windows accepted the package (ADR 4549), the "Microsoft Print To PDF" queue printed the
filled form as a page with no text on it: the printed PDF's text was empty and its structural
similarity to the original was 0.993, the figure ADR 4528 measured for a blank page. The page's
only marks are three `<Glyphs>` runs over one font ADR 4422 rebuilt.

That font is OpenType with CFF outlines, and its two tables disagreed about its glyph space. The
`head` table states `unitsPerEm` as a power of two up to 16 384 (`units_per_em`, so that each
coordinate crosses exactly). The `CFF ` Top DICT wrote no `FontMatrix`, and Technical Note 5176
section 9 gives it the default `[0.001 0 0 0.001 0 0]`: 1 000 units to the em. Nothing in the
OpenType `CFF ` chapter says which of the two a consumer scales by, so a font that states both
differently leaves the size of every glyph to the consumer. FreeType and fontTools take `head`;
`render-cpu` and our reader take `head`, so no local check could see it.

## Decision

1. **The Top DICT states `FontMatrix [1/units 0 0 1/units 0 0]`** (operator 12 7), `units` the
   `head` table's, the scale written as Technical Note 5176 section 4's real number. `units` is
   a power of two, so its reciprocal is exact and its shortest decimal reads back to it.
2. **The reader refuses a Top DICT whose `FontMatrix` is not that one**: a font that states two
   glyph spaces is one this writer no longer makes, and the read-back half of check 3 is where
   that is seen.

## Consequences

The rebuilt font is consistent whichever table a consumer reads. It was not the cause of the blank
print: CI run 47491823818 printed the form blank with this font, and the cause was the `fsType`
(ADR 4551). OTS (the OpenType sanitiser Chrome and Firefox use) and fontTools accept the font
before and after; the change stands on Technical Note 5176 alone.
