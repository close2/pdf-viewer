# 6758 — The peak of a page with one large photograph: its premultiplied copy per strip, then its decode

Session 2819. Status: **accepted** (a measurement; nothing built). Context: ADR 6413 (which asked for
this profile), ADR 6349, ADR 6311, ADR 0139 (strips), ADR 0025. Clauses: ISO 32000-2 §8.9.5.

## The question

ADR 6413 found that `GHOSTSCRIPT-696257-0`'s peak, about 1.4 GiB, was not set by the `DCTDecode`
copy it removed, and asked for a heap profile to name what was.

## What the heap profile says

Valgrind's massif over `safedocs composited --scale 1` (gates profile with line tables,
`RAYON_NUM_THREADS=4`): the peak is 1 436 311 184 bytes, reached while the page is drawn.

- **450 867 184 bytes**: the photograph's raster, 11 342 × 9 938 RGBA, as the sandbox answered it
  (`pdf_sandbox::Sandbox::decode`), held by the display list — the raster ADR 6413 made the only copy.
- **901 734 368 bytes, twice that**: `render_cpu::image::premultiplied_pixmap`, called from
  `CpuRasterizer::draw_image` inside `encode_in_strips_watched`. At this placement the image is not
  reduced (`reduced_images` answers nothing near one sample a pixel), so each strip converts the
  **whole** raster to a premultiplied `tiny-skia` pixmap, and two strips on two threads hold one each
  at the peak.

This is not the owner of ADR 6757's peak, which was the display list's rasters during
interpretation; it is a backend's transient during the draw, so this round builds nothing for it.

## And after ADR 6757

The page has no crop box and the photograph runs past its media box, so ADR 6757's window takes it
too, and each strip's copy is of the window. The same profile on that build peaks at 583 078 989 heap
bytes **during interpretation**: the frame's 450 867 184-byte raster as `pdf_sandbox::region::Region::
take` copies it out of the worker's shared-memory answer, beside the 112 716 796-byte plane of its
`/Mask` stencil (`mask::stencil_plane`), before the window replaces it. The parent's `VmHWM`, 997 MiB,
is that heap and the region's own 451 MB mapping, which a heap profile does not count.

## Where the next round starts

At the decode, not the draw. The frame is held twice while `Region::take` copies it — once in the
mapping, once in the `Vec` the list keeps — and the stencil's plane beside both. Either the window is
cut from the mapping, so the whole frame never reaches the heap (the request would carry the region it
may answer, or the copy would take only the window's rows), or the copy releases the mapping row band
by row band as it goes. A test in a child under one frame and a margin, failing on this tree, decides.
The draw-time copies stay the lever for a large photograph the page shows whole: the pixmap a strip
makes cut to the source rows its target rows sample, or one premultiplied pixmap per command shared
by the strips, as `reduced_images` shares a reduction.
