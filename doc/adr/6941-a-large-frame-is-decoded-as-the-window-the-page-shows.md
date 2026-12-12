# 6941 — A large frame is decoded as the window the page shows: the copy out of the region takes its rows

Session 2842. Status: **accepted**. Context: ADR 6757 (the window of a large raster), ADR 6758 (which
named this peak and its two ways), ADRs 4304, 4503, 4673, 4674 (the region and its copy), ADR 5110 (the
copy's own threads), ADR 6310 (a stencil on the image's grid). Clauses: ISO 32000-2 §14.11.2.1, §8.9.5.1,
§8.9.6.3, §8.9.6.4, §11.6.5.2.

## The question

ADR 6758 found `GHOSTSCRIPT-696257-0`'s peak at the decode: the frame's 451 MB raster copied whole out of
the worker's shared-memory answer by `Region::take`, beside its `/Mask` stencil's 113 MB plane and the
region's own 451 MB mapping, before ADR 6757's window replaced it. It offered two ways: the window cut from
the mapping (the request carries the window, or the copy takes only its rows), or the copy releasing the
mapping band by band.

## The decision

**The copy takes only the window's rows and columns.** The band-by-band release keeps the frame in the heap
whole — it only stops it being held twice — so it does not hold the bound this round set, one frame and a
margin, let alone keep the frame from the heap. Of the window's two forms, the parent-side copy is the
clearer: the worker is asked the same request and decodes the whole frame as before, its confinement and
its protocol unchanged, and the parent alone decides what of the answer it keeps.

- **At the `Do`**, where the placement and the page's boundary are known, the interpreter hands the decode
  what the page shows (`image::visible::Seen`); `image::visible::asked` places the window with the same
  arithmetic ADR 6757's cut uses, on the frame's grid, under the same rules (past `FLOOR` at four bytes a
  sample, at most half the grid, a page's own list, no tiling cell, not `Purpose::Print`).
- **The decode asks it only where every raster paired with the image is cut alike** (`dispatch::
  frame_window`): a `DCTDecode` frame on the dictionary's grid, no `/SMask` (§11.6.5.2's plane and `/Matte`
  pair on a grid of their own), and a `/Mask` that is absent, a colour key (§8.9.6.4, a test on each sample)
  or a stencil on the image's grid (§8.9.6.3), whose plane is cut to the same window. Elsewhere the frame is
  decoded whole and ADR 6757's cut applies at the `Do` as before.
- **In `pdf-sandbox`, the window is the parent's** (`decode_keeping`, `Window`): never sent; placed by
  `Window::within` in the grid the answer was held to, on the parent's side, before a byte is read
  (principle 3). `Region::take_rows` copies those rows, a scoped thread a part as `take` does (ADR 5110);
  a region made for this answer alone is mapped without populating, so the parent's resident set holds
  only the pages the window's rows cross. A kept region is viewed whole, populated, as before (ADR 4674).
  The destination faulted in while the worker decodes is the window's bytes (ADR 4673). Decoded in this
  process, or framed on the pipe, the whole exists already and the window is copied from it (`Jpeg::kept`).
- **The picture carries its place** (`Parts::within`, which `Parts::placement` returns), and is neither
  remembered in the page's raster cache nor the document's memo, whose keys name the whole image. Nothing it
  replaces was kept there: a window is asked only of a raster past both budgets.

## Evidence

`tests/visible_frame.rs`: a 4 608 × 4 096 frame (75.5 MB at four bytes a pixel) under a crop box 16 points
square. Interpreted in a child whose heap is bounded at half the frame, it passes; with the window planted
out at the `Do`, it fails. With a stencil on the frame's grid, the samples kept equal the same 76 × 68 window
cut from the whole frame decoded and masked, and the placement puts them where they lay. `region.rs` holds
the copy equal to the whole's cut in a kept region and in one of one answer, and refuses a window past the
answer.

## Measured

`GHOSTSCRIPT-696257-0`, `safedocs composited --scale 1`, gates profile, `RAYON_NUM_THREADS=4`, `main` and
this branch built from their own trees, ABBA twice, cold, at loads 60 to 62. The parent's `VmHWM` went from
996–997 MiB to 323–325 MiB; the worker's stayed 509–512 MiB. The page's time did not separate from the
load: taken 2.02–3.72 s against 1.88–2.48 s, drawn 0.29–0.52 s against 0.33–0.47 s, the composited pixel
count equal. Massif (one run each): the heap peak went from 583 079 628 bytes during interpretation to
224 380 112 bytes **during the draw**, where two strips each hold a 42 378 048-byte premultiplied copy of the
window (`render_cpu::image::premultiplied_pixmap`).

## Where the next round starts

At the draw, as ADR 6758 said it would once the decode was cut: each strip converts the whole command's
raster to a premultiplied pixmap. One pixmap per command shared by the strips, or each cut to the source rows
its target rows sample, is the lever, and it serves a photograph the page shows whole as well.
