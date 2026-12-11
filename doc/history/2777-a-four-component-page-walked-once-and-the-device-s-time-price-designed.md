# 2777 — A four-component page's walks measured once, and the device's time price designed

Lane 7, normal bottom-up, in `pdf-viewer-lane7` (`main` at `09edbfeb4`).

**What repeats (ADR 6421).** The brief's lead: `Accumulator::measure_overlapping_rows`, a fifth of
`GHOSTSCRIPT-692627-0.pdf`'s draw, re-measuring a stroke's rows per band, dash or join. `perf` on a
release probe put the walk at 25.7 % of samples; a census of it (temporary counters, not in the tree)
found none of the three — 89 618 walks, 89 536 of them outlines, one run each — but 46 413 walks with
the same outline bits, transform and region as an earlier one. The page composites in four components,
so its chromatic list and then `DisplayList::black` are drawn over one geometry: every mark twice.

**The fix.** `area::Kept`, made by `draw_shown` only where the list has a black half and handed to
both halves through `MaskCache::with_kept`: a walked mark's levels kept by the first half, found by
the measurement's whole input compared bit for bit, and written back by `max` as `read_off` writes
them. Bounded by 64 MiB of memory. `Region::surface_rows` is now the one statement of a region's rows
on the surface, read by `clear` and by the capture.

**Exact, and faster.** Interleaved, one rayon thread, to completion: base 20.85 / 20.16 s, after
17.05 / 17.20 s; digest `b3634de9b20f1784` in all four; peak 500 → 570 MiB, the bound spent.
`a_kept_walk_reads_back_what_measuring_the_mark_writes` holds the read-back to the measurement.

**The device's time price (ADR 6422).** Designed, not built: the count `edges_within` already makes at
`assisted` (raster-gpu) priced per edge and per cell, ADR 1831's rule asked there — the reroute
declined, or under `Coverage::Compute` the frame refused by a typed error filed under `Kept::Frame` and
drawn by `render-cpu` out loud — and `FrameCost` carrying the edges to the forecast. Owed first: the
compute route's time per edge and per cell on the RX 580 (4.27 s over 1.66 M edges is 2.6 µs an edge).

**Ledger and walks.** §10.7.4 stays `departed`, listing the new test. Page walk Stage 5 now says the
second half reads back the first's walks; it, its *whole walk* and the glyph walk's two are stamped.

**Gates.** `final.sh` over `-p render-cpu` plus `pdf-model`'s `corpus`, `raster_golden` and
`drawn_while_read` (gates profile, worker built in each hold; no public type changed, so no fuzz),
stamps equal: fmt 0, clippy 0, bins 0, windows 0, nextest 0 (327 of 327), audit difference failed 0,
expected 0, doc 0, conformance 0 (539 of 539), drawn_while_read 0; corpus 101 and raster_golden 101 on
`PDFBOX-3148-2-fuzzed.pdf` alone, the base's red that `main`'s `34150a8c5` fixed in lane 3's files —
raster_golden held 973 and moved that one, reports only. The oracle walk, started for item 1, was
stopped cold after 15 minutes: no lane holds a warm reference cache, and its hold queued lane 5.

**Left, in order.** (1) ADR 6422's measurement, then its build. (2) The rest of the second half's
repeated work over one geometry (stroking, integrals not walked); the walk's own cost on a crowded row.
