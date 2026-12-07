# 4999 — A raster past the frame budget is drawn in bands, and a page past it prints

Session 2599. Status: **accepted**. RFC 0017 section 3.8; ADRs 1930, 2132, 4427, 4545, 4975.

## Context

RFC 0017 section 3.8's row for `--raster` is "XPS package of PNG bands at the printer's
resolution". ADR 4975 sent every page as one image and left bands "to a round that measures a page
the whole-page raster cannot hold". Such a page did not print at all: `viewer_core`'s print page
refuses its target past `MAX_PIXELS`, 2^28, the bound every frame is drawn under
(`TargetSpec::for_page`'s `TargetTooLarge`), and `print-windows` then stopped the whole job with
status 5, "a page is past the size a page may be drawn at this resolution" — even a page of
vectors, of which the XPS writer draws no pixel. A Letter page passes 2^28 above about 1 695 dpi;
an A0 poster above about 417; `--dpi` takes up to 2 400.

## Decision

1. **The budget is the one that refused the page.** `print_job::xps::Options::band_pixels` is the
   most pixels one raster of a fallback region may hold; `print-windows` passes
   `viewer_core::MAX_PIXELS`. `None`, the default, keeps a region one raster.
2. **A band is the region's full width and as many whole rows as the budget holds**:
   `budget / width` rows, at least one; the last band takes what is left. A row is at most
   `MAX_EXTENT`, 2^24, so under a frame's budget a band is at least sixteen rows.
3. **Each band is a window of the page's own device grid** — `CpuRasterizer::rasterize_window`
   (ADRs 1930, 2132), which draws the pixels the page drawn whole has there — and is placed on the
   whole device pixels it covers, the next band starting on the row this one ends on. So a join is
   the page's own pixels on both sides and no seam: no row is drawn twice or left out, and no band
   is resampled. A region within the budget is drawn as before.
4. **The report keeps one line a region**: `Fallback::bands` counts its rasters, the text line says
   "in N bands" past one, and the JSON report carries `bands`.
5. **A page past the budget prints.** `print-windows` asks `TargetSpec::for_page` again for a page
   the core gave no target: where the refusal is `TargetTooLarge` it takes the target unbounded in
   pixels (still held to `MAX_EXTENT` a side) and replaces the core's sentence — written by
   `PrintPage::will_not_print`, which both crates now call — with one stating the page's pixels,
   the budget, and that its raster is drawn in bands. Every raster the job draws is still within
   the budget. Any other refusal stands. The core keeps the refusal for the hosts that draw the
   whole page (`viewer-host`'s sheet drawing and spool), which is what the budget is for.

## Consequences

Tests (`print-job`'s `bands.rs`): `--raster` on a 417 × 209 page under a budget of 50 rows is five
bands, one fallback stating five, and check 3's read-back is within a level of the oracle over the
page and, row by row, over the two rows either side of each join; within the budget, or with none,
it is one raster as before; a `Multiply` region is banded across its own width; a budget under one
row draws a row a band. `print-windows`' `placement.rs`: `two_sizes`' first page made 999 points
square at 1 200 dpi, 16 650 pixels a side, prints with no image and says why, where it stopped the
job with status 5 before. Not measured: a real band at 2^28 pixels, a gigabyte of RGBA, which no
test of a shared machine draws; the band's cost is a frame's, by construction.
