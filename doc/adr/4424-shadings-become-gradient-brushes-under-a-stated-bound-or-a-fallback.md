# 4424 — Shadings become gradient brushes under a stated bound, or a fallback

Session 2519. Status: **accepted**. A construction of RFC 0017 §3.5.

## Context

The list carries axial and radial shadings with a pre-sampled ramp of colour stops, a sampled
shading produced at device scale, and meshes of triangles and patches. ECMA-388 has
`LinearGradientBrush` and `RadialGradientBrush` (sections 13.5, 13.6, 18.3), with `SpreadMethod`
Pad, Reflect or Repeat, interpolation between stops in sRGB or scRGB, and a recommended limit of
100 stops per brush (section 18.2). Section 18.3.3's radial ellipses grow "from 0 to the RadiusX
and RadiusY attribute values" while the centre moves from `GradientOrigin` to `Center`, and "[i]f
the gradient origin is outside the circumference ... the effect will be as if a cone were drawn".

## Decision

1. **Ramps are re-stopped** to the fewest stops, at most 100, whose linear sRGB interpolation stays
   within 1/255 per channel of the oracle's ramp, `ColorInterpolationMode` `SRgbLinearInterpolation`.
   A ramp that needs more is a fallback element.
2. **Axial (§8.7.4.5.3)**: `StartPoint` and `EndPoint` from the axis, `SpreadMethod` Pad. An end
   without `Extend` is a clip to the half-plane at that end, since Pad paints past it.
3. **Radial (§8.7.4.5.4)**: with `r0 = 0`, `GradientOrigin` is the first centre and `Center`,
   `RadiusX`, `RadiusY` the second circle. With `r0 > 0` and `r0 ≠ r1`, the family of circles is
   extended back to the parameter where the radius is 0, which is ECMA-388's origin, and the ramp
   is mapped onto the remaining interval with transparent stops below it when the start does not
   extend. Equal radii with different centres has no apex, and is a fallback element. Every
   radial construction is admitted by check 3's read-back before it is written (ADR 4428).
4. **Function-based and sampled shadings (§8.7.4.5.2)** are fallback elements.
5. **Meshes (§8.7.4.5.5 to §8.7.4.5.8)** are flat-coloured triangles, subdivided until adjacent
   colours differ by at most 1/255 per channel, as paths, while the count stays under a bound the
   round that builds it measures against section 18.2's 1 000 000 elements per page; past it, a
   fallback element.

## Consequences

Gradient banding is the consumer's; the 1/255 bound is the writer's error before the consumer's.
On a v3 queue XGC may turn a gradient into bands or a bitmap (RFC 0017 §3.3).
