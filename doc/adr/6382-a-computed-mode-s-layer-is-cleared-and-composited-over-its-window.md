# 6382 — A computed mode's layer is cleared and composited over its mark's window

Status: **accepted**. ISO 32000-2 §11.3.5.3 (the four non-separable blend modes) and §11.7.4.3 (the
special blend mode overprinting uses), §11.3.3 (the basic compositing formula, where αs = 0 leaves
the backdrop); `CLAUDE.md` principles 2 and 4; ADRs 0047 (the modes this backend computes), 5405 (a
draw is charged what it composites), 5461 (a window, exact), 5565/5566 (a kept buffer, cleared where
it is read), 0219 (a band's own device map).

## Context

`GHOSTSCRIPT-692627-0.pdf` drew its first page in **293.4 s** at one thread. 3 946 of its marks are
overprinted, a few dozen pixels each, and a mode this backend computes draws its mark onto a layer
and composites the layer back (ADR 0047). Each such mark made that layer new — `Pixmap::new` the
surface's width by the band's height, 2 376 × 3 402 pixels, 32 MB zeroed — and `blend::composite`
walked every pixel of it: 3.2 × 10¹⁰ pixels for 311 M pixels of marks. ADR 5405's charge did not
see it, because the charge was already the mark's window: it counted what was composited *onto the
page*, correctly, and not what was cleared and walked to do it.

## Decision

- **The layer is a kept buffer**: `MaskCache::surface_buffer` hands out the surface-sized buffer the
  cache keeps for groups (ADR 5565), taken before the clip borrows the cache and given back once
  composited — also where the clip admits nothing.
- **Only the window is cleared, and only the window is composited**: `composited_window`, the
  rectangle the command is charged for (ADR 5405), now returned as pixels rather than as a count,
  read by both. `blend::composite` takes runs of pixels, one per window row (`window_pixels`).
- **The draw does not move.** The mark is drawn on the band's rows at the band's own device map, as
  before, so every mark lands on the same arithmetic (ADR 0219); a window-sized layer would shift it.
- **Exact.** The window bounds what the command can mark (its reach grown by a pixel, the columns
  its clip admits), so outside it a fresh layer would be transparent, and `blend::composite` leaves
  the backdrop under αs = 0 as it found it; the stale pixels a kept buffer holds outside the window
  are never read.

## Measured

- `a_computed_modes_layer_is_composited_over_its_window`: 140 marks under the five computed modes —
  fills, a mitred and a dashed round-capped stroke, a 0.3-pixel fill, every fifth cut by a band
  clip — byte-equal to `Whole::layers` (the layer cleared and composited across the band as it was),
  with equal spends and one buffer allocated for all of them.
- Release probe, `RAYON_NUM_THREADS=1`, main → this tree: 692627 **293.4 → 36.2–38.9 s**, raster
  byte-identical (FNV `d33452455b002b8a`). Its charge moved by 82 pixels, ADR 6381's group windows.

## What this does not settle

- What is left of 692627's 36 s: `Accumulator::measure_overlapping_rows` takes a fifth of it under
  the page's strokes, interpretation about a sixth; neither is a compositing cost.
- A separable mode is `tiny-skia`'s and never reaches the layer; nothing here changes its path.
