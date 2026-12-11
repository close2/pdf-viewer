# 6381 — A group's window is what its elements' clips admit

Status: **accepted**. ISO 32000-2 §8.5.4 ("the shape of a transparency group (defined as the union
of the shapes of its constituent objects) shall be influenced both by the clipping path in effect when
each of the objects is painted"), §11.4.4 and §11.4.5 (a group composited onto its backdrop);
`CLAUDE.md` principles 2 and 4; ADRs 5461 (a group composites back its window), 5565/5566 (the
buffer reused and cleared where it is read), 5405 (a draw is charged what it composites).

## Context

`GHOSTSCRIPT-692627-0.pdf` and `GHOSTSCRIPT-688696-0.pdf` were the two first pages past 150 s in the
safedocs survey (round 2764's handover). 688696 is 68 068 isolated, soft-masked groups, each holding
two images whose clips cut them to a few pixels; 69 346 of its 155 980 clipped leaves have a chain
whose links' bounds do not meet, so the draw gives them no mask and draws nothing. `group_window`
measured a group by `surface::marks_extent`, the leaves' own extents with no clip: the windows summed
to 13.1 G pixels on a 792 × 612 page, and the page drew in **314.7 s** at one thread
(`composite_window` 25 %, `composite_back` 16 %, `cut_window` 7 % of round 2764's profile).

## Decision

- **A leaf's extent is cut to its clip chain's bounds** (`surface::within_clip`), and a group's
  elements to the group's own clip. The bounds are `mask_cache::chain_bounds`, the function
  `MaskCache::build` itself now bands a chain's mask by (`ChainBounds::meet`, with `room_for_marks`'
  pixel for a collapsed link), so the window's "admits nothing" is the draw's own answer and not a
  second reading of it — `DisplayList::clip_bounds` was tried first and is not: it leaves out the
  pixel a link of no height rules past its own bound.
- **Exact.** Every caller rounds an extent outward and widens it by a pixel, and rounding outward is
  monotone, so the widened pixels of `leaf ∩ chain` are the widened pixels of each intersected. Where
  the two rectangles do not meet that equality fails — their margins can share a pixel — and the
  leaf's own extent is kept, as where the chain cannot be measured.
- **A group whose elements mark nothing is not drawn** (`Reach::Nothing`): it has none, or every one is
  cut away. Every way a buffer comes back leaves the backdrop under a buffer that is still what it
  started as (ADR 5461's argument). It was `Reach::Surface`, which composited, and charged, the band.
- `soft_mask::marked_rows` reads the same extents, so a mask group's rows narrow with them.

## Measured

- `a_group_comes_back_over_what_its_elements_clips_admit` (60 groups of sheet-wide marks cut by five
  kinds of chain) holds the windowed page byte-equal to the whole-band groups of `Whole::groups` on a page, a strip and a window,
  and its spend under 1.4 M pixels; it **failed first** at 8 493 594 — the twelve groups cut to nothing
  came back across the sheet — which is what moved the third bullet into this decision.
- Release probe (interpret, then `CpuRasterizer::new()` at 1:1, `RAYON_NUM_THREADS=1`), main →
  this tree, rasters byte-identical (FNV digests `54697a27b1eef5dc`, `d33452455b002b8a`): 688696
  **314.7 → 27.8–34.0 s**, composited 13 118 732 595 → 6 117 915 pixels; 692627 unchanged by this half.

## What this does not settle

- An unclipped element nested in a clipped group is still drawn, and charged, across its own reach
  before the group's clip cuts it back; narrowing the element's draw is a change to its arithmetic
  (the band it is drawn from), which ADR 0219 prices and this does not take.
