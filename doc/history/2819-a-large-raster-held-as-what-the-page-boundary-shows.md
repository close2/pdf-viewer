# 2819 — A large raster held as what the page's boundary shows

Lane 3, `round-2819` (`main` after 2816). ADRs 6757, 6758.

**Who held the rasters (ADR 6757).** Massif on `GHOSTSCRIPT-702872-0`: 1.19 of the peak's 1.29 GB
is the thirteen 91 440 696-byte coverages, read from the worker's answer and kept as they are by each
`Command::Image` and the resident account until the page is dropped; no cache holds one, none is
copied or expanded, and every redraw reads all thirteen. But the crop box is 79 × 66 points of a
1428 × 2075-point map: 0.18 % of each can be shown, and §14.11.2.1 crops the rest on every backend.
**Built**: at its `Do`, a raster past 64 MiB on a page's own list, outside a tiling cell and not
under `Purpose::Print`, is cut to the samples whose squares meet the content clip, two more a side,
and placed where it lay (`image::visible_window`), before the account pins it. A divided page's
pieces (ADR 1880) state the page's boundary too, so a page read in pieces cuts what it cuts whole.

**Tests first.** Three 10 240 × 8 192 stencils, a 16-point crop box: interpreted under one coverage,
two packed grids and 8 MiB, drawn where the whole lay; with the cut planted out both fail. Unit tests
hold the window's rows, columns and placement, a quarter turn among them.

**696257's peak (ADR 6758).** Massif on `main`: 1.44 GB at the draw, its photograph's 451 MB raster
and two 451 MB premultiplied copies (`premultiplied_pixmap`, one a strip). Another owner, so nothing
built for it; but the photograph runs past the page, and the cut shrinks both. Re-profiled, the peak
is the decode: 583 MB of heap (`Region::take`'s copy of the frame, the stencil's plane) and the
451 MB mapping.

**Numbers** (`safedocs composited --scale 1`, gates profile, ABBA ×2, cold, `VmHWM`, load 41–71;
workers unchanged). 702872: parent 1240 → 195 MiB, drawn 1.26–2.35 → 0.01–0.03 s, wall 19.9–29.6 s
against 16.7–29.2 s. 696257: parent 1324–1411 → 996–998 MiB, drawn 0.55–1.05 → 0.26–0.35 s, wall
2.56–3.87 → 1.67–2.17 s. Pixels at scale 1: 702872 in place (least difference at no shift, ink equal),
1 896 of 5 293 differ by ≤ 67 levels, the averaging blocks' phase on hairlines (ADR 6757's priced
choice); 696257, 562 of 8 036 464; `raster_golden`'s `issue12841_reduced.pdf` likewise (99.8 % of its
changes under 16 levels), regenerated, 973 held. **Ledger.** 14.11.2.1 implemented → implemented.

**Gates.** `final.sh`, one stamp start to end, 42 packages: fmt 0, clippy 0, bins 0, Windows lint 0,
nextest 0 (11 882 of 11 882; `audit-diff` 0 of an empty manifest), doc 0, conformance 100 (this
paragraph, written after; then 0), fuzz 0, corpus 0, `raster_golden` 0, `drawn_while_read` 0,
`turn_path` 101 (six bands on three pages whose lists, and CPU pixels, are main's: load 20–115),
`launch_path` 137 (`bounded.sh`'s 6 GiB tree killed its release build; not run).

**Left, in order.** (1) The decode's copy out of the region (ADR 6758). (2) The strip's whole-image
pixmap, for a photograph shown whole (ADR 6758). (3) ADR 6734's paired reduction under a mask.
