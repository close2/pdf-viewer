# 2772 — A group's window cut by its elements' clips, and a computed mode's layer by its mark's

Lane 7, normal bottom-up, in `pdf-viewer-lane7` (`main` at `ff4c3395b`).

**The two hangs.** Round 2764's survey left two first pages past its 150 s wall. Each was drawn to
completion by a one-off release probe (interpret, then `CpuRasterizer::new()` at 1:1, one rayon
thread) and profiled with `perf`; the probe is not in the tree.

**688696 (ADR 6381).** 68 068 soft-masked isolated groups, each of two clipped images. A group's
window was its elements' extents without their clips: 13.1 G pixels on a 792 × 612 page. A leaf's
extent is now cut to its clip chain's bounds, by `chain_bounds`, the rule `MaskCache::build` itself
now bands a mask by; `clip_bounds`, tried first, kept whole extents for the 69 346 chains that admit
nothing (5.5 G pixels left). A group whose elements mark nothing is not drawn: the new test failed
first at 8 493 594 pixels, on twelve groups cut to nothing that came back across the sheet.
314.7 s → 27.8–34.0 s at one thread, composited 13 118 732 595 → 6 117 915 pixels.

**692627 (ADR 6382).** 3 946 overprinted marks, each drawn onto a new 2 376 × 3 402 layer that was
zeroed and composited whole: 3.2 × 10¹⁰ pixels for 311 M pixels of marks, which ADR 5405's charge
never saw because it counts only what reaches the page. The layer is now the cache's kept buffer,
and only the window the mark is charged for is cleared and composited; the draw stays on the band's
own device map. 293.4 s → 36.2–38.9 s at one thread.

**Exact.** Both rasters are byte-identical to main's (FNV `54697a27b1eef5dc`, `d33452455b002b8a`),
and two new tests hold each fix byte-equal to the construction it narrows (`Whole::groups`,
`Whole::layers`). Safedocs built from this tree, under round 2764's survey probe (one thread,
1.9 GiB, 150 s): 688696 rc 124 → 0 in 32.75 s, 692627 rc 124 → 0 in 40.55 s.

**Ledger.** 8.5.4, 11.4.4, 11.3.5.3 and 11.7.4.3 stay `implemented`, each listing its new test.
**The walk.** Stages 5 and 6 of the page walk were re-read whole; nothing in them was false; stamped.

**Gates.** `final.sh` over `-p render-cpu` plus `pdf-model`'s `corpus` and `raster_golden` (gates
profile, worker built in each hold); no public type changed, so no fuzz stage. The first run failed
clippy and windows (101) on a fourth test switch on `MaskCache`, now one `Whole`, and an unnamed
tuple, and conformance (100) on this record and the two stages' stamps. The second, on the final
source, stamps equal: fmt 0, clippy 0, bins 0, windows 0, nextest 0 (326 of 326), audit difference
failed 0, expected 0, doc 0, corpus 0, raster_golden 0 (966 first pages draw what they drew; the
strips line is main's), conformance 0 (539 of 539).

**Left, in order.** (1) 692627's `Accumulator::measure_overlapping_rows`, a fifth of its 36 s under
its strokes. (2) `huge-16.pdf`'s device price (4.27 s), not started.
