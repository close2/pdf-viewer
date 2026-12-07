# 4896 — A luminosity mask has no statement, and its bounded one is a raster mask

Session 2586. Status: **accepted** (the reading); the construction is **proposed**. Keeps ADR 4425
point 3; review 2584's stale row "luminosity mask, mask with `/TR`". ECMA-388 sections 13.8, 18.5;
ISO 32000-2 §11.5.3, §11.6.5.1, §11.6.5.2.

## Context

§11.6.5.1 derives a luminosity mask's values from the colour of its group composited over `/BC`,
converted to a luminosity, and passed through `/TR` where one is given. ECMA-388 section 13.8: an
opacity mask's "per-pixel opacity ... is determined by the alpha channel of each pixel in the mask.
The color channels of the brush are ignored." Nothing in ECMA-388 turns a colour into an alpha.

## Decision

1. **No exact statement exists.** Restating the mask group's colours as alphas agrees only where its
   marks do not overlap: an opaque grey `g2` over `g1` has the luminosity `g2`, and the alphas the
   same marks would carry compose to `g2 + g1·(1 − g2)`. A `/TR` is any function of the value and
   has no counterpart at all. The command stays `MaskNotAlpha`'s region.
2. **The bounded statement is ADR 4425 point 3's**: the masked content as markup, under an
   `OpacityMask` that is an `ImageBrush` of the oracle's mask values at the job's pixels — drawn as
   one opaque black rectangle under the same mask over the white page, the alpha being
   `1 − value/255` — placed over the content's device bounds. It is exact at the job's resolution
   and at a finer one differs only within a job pixel of the mask's own edges; text and vector
   edges stay sharp. Building it needs the reader to read an `ImageBrush` mask (check 3) and the
   brush's placement under a rotated job; it is the next round's on this route.

## Consequences

None in the package this round. RFC 0017 §3.5's row names the bound and the step left.
