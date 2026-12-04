# 4479 — A glyph run places each glyph where the list did, and maps its text in clusters

Session 2527. Status: **accepted**. Builds ADR 4422 point 3; ECMA-388 sections 12.1, 12.1.3,
12.1.4.

## Context

ECMA-388 section 12.1 places a run's glyphs from `OriginX`/`OriginY` by advances "in hundredths of
the font em size", and section 12.1.3 says "the advance MUST be calculated as the exact unrounded
origin of the subsequent glyph" [M5.6] and "MUST be 0 or greater" [M5.26]. The list gives every
glyph a transform of its own.

## Decision

1. **A run** is consecutive glyph fills of one font, one colour and one clip chain whose
   transforms share their linear part `A` bit for bit. Each origin must lie along `A`'s x axis at
   or past the last one.
2. **`FontRenderingEmSize` is the power of two nearest √|det A|.** `RenderTransform` is `A` with y
   flipped, divided by it, which is exact, and its offset is the first glyph's own translation. So
   the reader gives back the first glyph's transform exactly. It gives each later glyph's back
   within the rounding of one `f64` product.
3. **A glyph joins a run only where the origin the reader computes lies within 10⁻⁴ device pixels
   of the list's.** At that distance an edge pixel's coverage moves by 0.0255 of a level, far inside
   ADR 4448's one level. Otherwise the run ends and the glyph starts another.
4. **Text.** `UnicodeString` is the glyphs' readbacks in order. A glyph whose readback is `k` UTF-16
   code units opens a cluster `(k:1)`, and one that read back nothing joins the cluster before it,
   since "Cluster maps that specify 0:n or n:0 mappings are invalid". A run whose first glyph read
   back nothing holds only such glyphs and states no `UnicodeString`. Text XML 1.0 cannot carry
   counts as nothing. A leading `{` is escaped as `{}` [M5.7].

## Consequences

On the four section 2.2 samples, every glyph the side table named went into a run, the read-back
stayed within one level, and no inked pixel was lost. The packages shrank: `ausgabe1-evince` went
from 5.01 MB to 3.14 MB, `price` from 0.72 to 0.50, and `SampleTransparent` from 0.200 to 0.197.
`eog-1200dpi` has no text and is unchanged.
