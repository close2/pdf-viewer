# 4927 — A mask ECMA-388 cannot state is an image brush of the oracle's values at the job's pixels

Session 2590. Status: **accepted**. Builds ADR 4896's bounded statement and ADR 4425 point 3;
RFC 0017 §3.5's row "luminosity soft mask, or any mask with `/TR`". ECMA-388 sections 13.4.1,
13.8; ISO 32000-2 §11.4.7, §11.5.3, §11.6.5.1.

## Context

§11.6.5.1 derives a luminosity mask's values from its group's colour and passes any mask through
`/TR`; ECMA-388 section 13.8 reads only an opacity mask's alpha, and nothing in it turns a colour
into one (ADR 4896), so `xps::write` drew such a mask's command as the oracle's region.

## Decision

1. **The mask is the oracle's values.** One opaque black rectangle over the masked command's
   device extent (a pixel wider each side), under the same mask, drawn by `render-cpu` on its
   white page (§11.4.7): where the mask is `m` the oracle paints `v = (1 − m)·255`, so the brush's
   PNG is black with alpha `255 − v`, one image pixel a job pixel. The masked command is written
   as markup inside the canvas, so its text and edges stay vectors.
2. **Placement**: the brush's viewport is the unit square, its `Transform` the unit square onto
   the device rectangle (first row at the top) and from there into the list's space, so any job
   transform — turned, scaled, placed in a cell — puts it on the pixels it was drawn for.
3. **The reader** reads an `ImageBrush` opacity mask over the unit square as an alpha mask of one
   image, the flip of §8.9.4's unit square undone; anything else in the brush is refused.
4. **The bound**: the alpha stored is within half a level of the oracle's `m`, so a masked channel
   `b + m·(c − b)` is within half a level before both sides round: one level, check 3's own. At a
   finer resolution than the job's the brush differs only within a job pixel of the mask's edges.
5. `Construct::MaskNotAlpha` is retired; no mask is a region of its own.

## Consequences

`tests/raster_masks.rs` failed first on the region, and now reads the brush's numbers from the
markup (covering the content, at most two and a half job pixels past it, one image pixel a job
pixel), upright and turned a quarter, within one level. `print-windows`'s `soft-masks.pdf` dry-runs
with no region and CI prints it. A mask brush is as large as the region it replaces.
