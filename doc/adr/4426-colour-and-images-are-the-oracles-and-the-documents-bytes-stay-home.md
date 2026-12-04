# 4426 — Colour and images are the oracle's, and the document's bytes stay at home

Session 2519. Status: **accepted**. A construction of RFC 0017 §3.5; ADR 4421 point 5; Q1835 asks
the owner whether to go further.

## Context

The list's colour is straight RGBA in the oracle's RGB, already converted (§8.6); its images are
decoded RGBA8 with every mask folded into alpha (§8.9.6). ECMA-388 section 15.1 also offers CMYK,
N-channel and named colours through ICC profiles, and JPEG, PNG, TIFF and JPEG XR image parts
(section 9.1.5).

## Decision

1. **Colour is 8-bit sRGB `#AARRGGBB`**, the list's colour quantised as `render-cpu` quantises it.
   A spot colour (§8.6.6.4, §8.6.6.5) is the alternate the oracle drew. Sending the document's own
   CMYK, ICC or spot values would print differently from the screen, which ADR 4339 forbids as a
   default; Q1835 asks the owner whether a printer's native colour is wanted as an option.
2. **Images are PNG of the decoded samples**, alpha included, at native resolution capped at the
   job's resolution (the oracle's reduction above it). A `DCTDecode` image is not passed through:
   its bytes would reach Windows' decoder. It costs three to ten times its JPEG size; Q1835 asks.
3. **`/Interpolate false` under magnification (§8.9.5.3)** is enlarged by a whole factor,
   nearest-neighbour, until a sample covers at most one device pixel, so a consumer that smooths
   cannot blur it.
4. **Transfer functions (§10.5)**, which the oracle applies after compositing, are applied to each
   colour, stop and sample before writing where every mark carrying one is opaque and nothing
   transparent is composited with it; there the two orders agree except at anti-aliased edges.
   Otherwise the page is a fallback (ADR 4427).

## Consequences

The package's colour is the screen's. A printer's colour management then treats it as sRGB, which
is the same assumption the raster route made.
