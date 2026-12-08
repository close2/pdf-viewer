# 5094 — An affine transfer maps an image's samples, a ramp's stops and a group's elements

Session 2611. Status: **accepted and built** (`classify::mapped_mark`, `AffineTransfer::image` and
`::shading`). Widens ADR 4965; keeps ADRs 4896 and 4927. ISO 32000-2 §10.5, §11.4, §11.6.5.2,
§11.7.5.2; ECMA-388 sections 13.2 and 13.3.

## Context

ADR 4965 rewrote each colour through a page's affine transfer where every mark is a solid opaque
colour under `Normal`. Record 2595 left images, shadings, groups and soft masks' negative `/TR`.

## Decision

1. **The argument is convexity, not solidity.** A pixel is `Σ wᵢ·cᵢ + w₀·paper` whenever every
   compositing step is `Normal`'s convex combination, so an affine `T` gives `Σ wᵢ·T(cᵢ)` over
   the paper ADR 4965 already conditions. It holds for any colour the writer states:
   - **an image's samples**, opaque, alpha one, unmasked: each through the oracle's own byte
     tables. Exact where a sample is a pixel; where the consumer interpolates or reduces, a
     convex combination of samples, within the tables' half level. A JPEG is not passed through
     (its codestream holds the unmapped samples); the mapped copy is keyed by its PNG's bytes.
   - **an axial or radial ramp**, opaque and not the oracle's raster: each stop through `T`;
     section 13.2's brush interpolates stops linearly as the ramp does, and `T` maps a line to a
     line, so the restopping bound is unchanged.
   - **a group** of alpha one under `Normal` with no mask whose elements qualify: §11.4 composites
     them convexly. The channel records elementary marks (§11.7.5.2), so the count is theirs.
2. **What stays the page**, each by its reason: a mesh (no one ramp; its triangles' colours would
   need the same mapping through `mesh::brush`), a function shading (already a region), a mark
   under a soft mask, a blend mode or an alpha below one (the pixel is no longer the topmost
   object's alone, or takes the default).
3. **A soft mask's `/TR`** — the negative `1 − x` in 3 819 of the census's 3 820 — is already
   ADR 4927's raster mask: the oracle's mask values, `/TR` applied, as an `ImageBrush` alpha,
   within one level at the job's resolution. Section 13.8 reads an alpha and has no inverse of
   it, so no exact statement exists (ADR 4896); the bounded one stands, and is the route.

## Consequences

`stated_constructions.rs`: an image, an axial ramp and a group on the inverted page read back
within the level with no region, and an image with a translucent sample stays the page.
