# 4784 — A glyph run holds at most five thousand glyphs

Session 2572. Status: **accepted**. ADRs 4422, 4477; review 2572 finding 4.

## Decision

A `<Glyphs>` run ends at its 5 000th glyph and the next glyph begins another
(`runs::MOST_GLYPHS_PER_RUN`). ECMA-388 section 18.2's Table 18–1 recommends 5 000 "Number of glyphs
per <Glyphs> element" as a consumer's minimum, a producer "SHOULD produce only `OpenXPS` Documents
that stay within these implementation limits" [S11.8], and a consumer past its own limit "MUST
instantiate an error condition" [M11.5] — which loses the page, text and all. The cost is one more
element per 5 000 glyphs; each run places its first glyph exactly, so the split moves nothing.
