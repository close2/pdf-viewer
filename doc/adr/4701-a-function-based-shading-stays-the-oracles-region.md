# 4701 — A function-based shading stays the oracle's region

Session 2559. Status: **accepted**. Keeps ADR 4424 point 4 for §8.7.4.5.2 after reading ECMA-388
section 13 for a brush that could state it; RFC 0017 §3.5.

## Context

ISO 32000-2 §8.7.4.5.2: "In Type 1 (function-based) shadings, the colour at every point in the
domain is defined by a specified mathematical function. The function need not be smooth or
continuous." ECMA-388 section 13 has five brushes: `SolidColorBrush`, `ImageBrush`, `VisualBrush`,
`LinearGradientBrush` and `RadialGradientBrush`. The two gradients colour a point from one scalar —
its projection on a line (section 18.3.2 step 8) or its ellipse (section 18.3.3) — so neither states
a function of two coordinates. An `ImageBrush` of the function's samples is a raster, and a
`VisualBrush` of flat cells is a raster drawn as paths.

## Decision

1. **A function-based shading is a `Construct::Shading` region**, the oracle's raster of the
   element (ADR 4427), and is named in the job's report as every region is.
2. **No special case is carved out.** A function of two coordinates that happens to vary along one
   direction is an axial shading the producer did not write as one; detecting it means evaluating
   the function over its domain to establish a property the file does not state, and the region
   already prints exactly what the oracle drew.

## Consequences

The region is at the job's resolution, which is the cost RFC 0017 §2 measures for every region; the
row in §3.5's table stays "fallback, the element".
