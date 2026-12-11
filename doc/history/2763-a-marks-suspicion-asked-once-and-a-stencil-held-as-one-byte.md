# 2763 — A mark's suspicion asked once a column span, and a stencil held as one byte a sample

Lane 3, `round-2763` (`main` after 2754), two parts with a handover; nothing of round 2760's touched.

**The hangs (ADR 6309).** `area::suspected_beyond` (ADR 1837) accumulated every row of a mark outside
its region, for every clip chain. A tiling hands the clip cache one chain per cell (§8.7.3, Table 74):
`poppler-94351-0` builds 75 000 under one page-wide path. `area::Suspicions` keeps the first and last
overlapping row per (path, transform, left, width), across chains. It is exact: a row's deposits are
the same bits in any span of rows. Two tests (`area.rs`, `mask_cache.rs`) failed first with the memo
bypassed. Release, four threads, against more than 120 s on main: 94351 19.5 s 223 MiB and LINK-250
22.9 s 297 MiB complete; 95362 41.7 s 260 MiB, 96728 (= 57-0) 182.5 s 1.6 GiB, at `MAX_TILE_COPIES`.

**The slow three, profiled and not fixed.** Each tiling cell costs one chain build over the painted
path. On 95362, tracing the path's edges is a quarter, zeroing buffers made per chain a fifth, the
suspect rows' walk a fifth and `read_off` a tenth; on 96728 `scan::mask_fill` is 35%. The cost is
linear in cells, and `MAX_TILE_COPIES`, which both pages reach, bounds each tiling. The lever: build
a cell's clip from the painted path's band coverage, made once (`mask_cache.rs`, `scan.rs`).

**Memory (ADRs 6310, 6311).** `GHOSTSCRIPT-696257-0`'s 2177 MiB peak matches five 450 MB rasters:
the decode's `Vec` beside its `Arc` copy, the stencil as RGBA, the combination as `Vec` and `Arc`.
The samples now move into the `Arc`, and the stencil is one byte a sample, multiplied in place on the
image's grid: 1330 MiB; a `mask.rs` test failed first with that branch skipped. The other five do not
move: resident rasters set their peak, and `RESIDENT_BYTES` (3 GiB) refused GS-691418 and GS-698711
by name. Found: the headroom's one raster is two at the `Arc` copy, and three with a stencil.

**Drew nothing.** `pdf.js-9632-*` is one CCITT image of 311 040 000 samples, past `MAX_SAMPLES` (2²⁸,
principle 3's, no clause). §7.4.9 NOTE 3 licenses a reduced decode for JPX alone (ADR 0321); for CCITT
it is this reader's choice, asked as Q2264 (a mean reduction said out loud). Refused until answered.

**Walk and ledger.** Stage 5 of `how-a-page-lands-on-the-screen.md` re-read whole, corrected (ADR 1341)
and stamped. §10.7.4 stays `departed` and §8.9.6.3 `implemented`, with notes and tests added.

**Gates.** `final.sh`, `-p render-cpu -p pdf-model`: fmt 0, bins 0, nextest 0 (3826 passed; audit diff
0 against 0), doc 0, model_corpus 0, raster_golden 0; drawn_while_read 101 on main's four (`devicen`,
`issue17929`, `issue18816`, `issue2391-2`; round 2761's). clippy, windows and conformance failed on
this round's own lines; fixed and rerun: clippy 0, conformance 0 (537), image lib tests 0 (27), and
windows 101 on `viewer-host`'s `x_lock.rs` alone (main's), 0 over `render-cpu` and `pdf-model`.

**Left, in order.** (1) The tiling cell lever. (2) Q2264's answer. (3) The headroom's copy
(`resident.rs`). (4) Grey held as RGBA (`pdf_render::Image`). (5) The rest of the 646 drew-nothing.
