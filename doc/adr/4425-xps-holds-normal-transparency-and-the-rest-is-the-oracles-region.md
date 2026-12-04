# 4425 — XPS holds §11's Normal transparency, and the rest is the oracle's region

Session 2519. Status: **accepted**. A construction of RFC 0017 §3.5.

## Context

ECMA-388 section 18.5 composes by "the painter's model with alpha channel". An element's `Opacity`
multiplies its alpha (section 14.1), an `OpacityMask`'s "per-pixel opacity ... is determined by the
alpha channel of each pixel in the mask. The color channels of the brush are ignored" (section
13.8), and a canvas with either is drawn on "a temporary surface" set "to 0.0 (transparent)" and
then onto its container (section 18.5 rule 6). That is ISO 32000-2's isolated, non-knockout group
under `Normal`. There is no blend mode, knockout, blending colour space or overprint.

## Decision

1. **Exact**: constant alpha (§11.6.4.4) as `Opacity`; an isolated non-knockout group whose blend
   mode is `Normal` or `Compatible` as a `<Canvas>`; an alpha soft mask without `/TR` (§11.6.5.1)
   as an `OpacityMask` holding a `VisualBrush` of the mask's commands. A filled-and-stroked path
   with opacity uses section 18.5 rule 5's temporary canvas, which is §11's composition of the fill
   and stroke as one object.
2. **Constructed**: a non-isolated group whose contents are all `Normal` is written as the same
   canvas. With B(cb, cs) = cs the compositing of §11.4.4 is associative, so removing the backdrop
   and compositing the group back gives the sequential result. `alpha_is_shape` changes nothing
   outside a knockout group, because shape and opacity multiply the same way in the result.
3. **Constructed, the mask a raster**: a luminosity mask, or any mask with a transfer function,
   becomes an `ImageBrush` opacity mask whose alpha is the oracle's mask values at the job's
   resolution. The content it masks stays vector.
4. **Fallback region**: a blend mode other than `Normal`/`Compatible` (§11.3.5), a knockout group or
   knockout shape (§11.4.6), a group with a non-RGB blending colour space (§11.3.4, §11.6.6), and
   the list's `Overprint` mode (§11.7.4). The region is the oracle's raster of everything painted up
   to and including the group, over the group's bounding box (ADR 4427), because each of these
   reads the backdrop.

## Consequences

Pages made by Cairo, whose whole-page transparency groups blew up PostScript in bug 693016, are a
`Normal` group each and print as vectors. A page whose regions cover more than half its area is
one raster (ADR 4427). On a v3 queue XGC removes opacity algebraically where it can and flattens
the rest (RFC 0017 §3.3).
