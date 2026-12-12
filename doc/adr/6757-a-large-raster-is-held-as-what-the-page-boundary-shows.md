# 6757 — A large raster is held as the window of it the page's boundary can show

Session 2819. Status: **accepted**. Context: ADR 6311 (the resident account), ADR 6349 (the decode
writes where the list keeps), ADR 6413, ADR 6733, ADR 0430 (a tiling cell copied), ADR 4493 (a print
job's passthrough), ADR 0025 (area averaging). Clauses: ISO 32000-2 §14.11.2.1, §8.9.5.1.

## The question

`GHOSTSCRIPT-702872-0` draws thirteen 23 796 × 34 584 image masks reduced at k = 3 (ADR 6733), and
its parent's peak went from 193 to 1240 MiB. Which owner holds each raster, for how long, and is each
needed after it is composited?

## What the heap profile says

Valgrind's massif over `safedocs composited --scale 1` (gates profile with line tables), one run:
the peak is 1 290 594 496 bytes, of which 1 188 729 180 — thirteen 91 440 696-byte coverages, one
byte a sample (`SampleLayout::Coverage`), are allocated where the worker's answer is read
(`pdf_sandbox::protocol::Tail::into_vec`) and kept as they are. The heap climbs in thirteen steps
during interpretation and stays flat until the page is dropped. Each is held by its
`Command::Image` in the display list and pinned by the page's resident account
(`content/resident.rs`); neither the page's raster cache nor the document's memo keeps one, since
each is past both 64 MiB budgets. **Nothing is copied or expanded**: the coverage is already the
one-byte layout, and no two masks are one stream. The rasterizer draws all of them on every redraw,
so in the list as it stood every raster was needed for as long as the list lives.

What the profile does not show, the page does: its `/CropBox` is `[515.781 1813.88 594.654
1880.31]`, 79 × 66 points of a 1428 × 2075-point map. Each mask covers the whole map, so 0.18 % of
each raster can ever be shown.

## The decision

ISO 32000-2 §14.11.2.1: "The crop box defines the region to which the contents of the page shall be
clipped (cropped) when displayed or printed." Every backend applies the list's content clip to all it
draws, so a sample whose square lies wholly outside it is never shown, at any magnification.

- **A large raster is cut, at its `Do`, to the samples whose squares meet the content clip**, mapped
  into the image's unit square, widened by two samples a side (a filter's neighbour and the inverse
  placement's `f32` rounding), and placed by the part of the unit square it covers
  (`image::visible_window`, `Interpreter::within_the_page`). Before the account charges it, so the
  account pins the window; the whole is dropped with the decode's `Parts`.
- **Where**: a page's own list (one with a content clip); outside a tiling cell, whose commands are
  copied to other sites after they are made (ADR 0430); not under `Purpose::Print`, whose job may
  pass a `DCTDecode` codestream through and match it to the samples by identity (ADR 4493); a raster
  past the raster cache's 64 MiB, which no cache keeps, so the window replaces it rather than sitting
  beside a cached whole; and a window at most half the grid.
- **A page read in pieces states the same boundary** (ADR 1880): each piece's scratch interpreter
  sets the page's content clip on its list as `interpret_into` does on the page's, so a piece cuts
  what the page read whole cuts. Without it `drawn_while_read` found `issue12841_reduced.pdf` read in
  pieces unequal to the page read whole.
- **Its one cost is a choice, not a clause's**: a backend that averages squares of samples for a
  smaller drawing (ADR 0025) counts them from the window's first sample instead of the image's, so a
  pixel may average a neighbouring square. §8.9.5 maps samples onto the unit square and states nothing
  of a device's resampling.

## Evidence

`tests/visible_window.rs`: three 10 240 × 8 192 stencils (83.9 MB of coverage each) on a page whose
crop box is 16 points square, interpreted in a child under one coverage, two packed grids and 8 MiB.
On the source without the cut it is refused an allocation; with it, it passes, and the list holds
three 82 × 66 windows that draw the stencil's corner where the whole lay. `image::visible`'s own
tests hold the window's rows, columns and placement, a quarter turn among them.

The witness, ABBA against `main`, is in round 2819's record: the parent's peak 1240 → 195 MiB.
Both builds' first pages at scale 1, compared: `GHOSTSCRIPT-702872-0`'s 79 × 67 pixels are in place
(the mean difference is least at no shift, 3.1 levels against 7.7 to 10.8 a pixel off; ink 10.90 % and
10.86 %), and 1 896 of 5 293 differ, by up to 67 levels, which is the block phase above on a map's
hairlines. `GHOSTSCRIPT-696257-0`, whose photograph runs past its page and is cut too: 562 of
8 036 464 differ. Of `raster_golden`'s 974 first pages one moved, `issue12841_reduced.pdf`, a
5280 × 3792 photograph past its page: in place (least difference at no shift, ink equal to 0.003 %),
315 739 of 484 704 pixels differ, 315 157 of them by under 16 levels; regenerated.

## What this does not answer

A raster the page's boundary shows whole is held whole: `PDFBOX-1350-0`'s and `1161228`'s rasters
(ADR 6311) are not cut by this. And the peak of `GHOSTSCRIPT-696257-0` is another owner (ADR 6758): its photograph is cut by this too, and what is left is its decode.
