# 2768 — A decode writes its raster where the list keeps it, and a stencil is a plane first

Lane 3, `round-2768` (`main` after 2763), two items; the second measured and handed over designed.

**The copies (ADR 6349).** `RESIDENT_HEADROOM` keeps one raster beside the account, but a decode
built its raster in a `Vec` and handed `Image` an `Arc<[u8]>`, which cannot adopt it: two rasters at
the copy, three with a stencil on the image's grid. Every route that builds a raster now builds it
in its `Arc` (`unpack::shared_raster`: `unpack`'s four producers, which serve raw, CCITT and JBIG2
samples; JPX; the finer-grid combination), a short raster paired with a mask is built whole from
the start, and the stencil is reduced to its one-byte plane before the image's samples are made.
`tests/resident_headroom.rs` decodes a 2048² image in a child under raster + grid + 1 MiB, and with
a same-grid stencil under raster + plane + grids + 1 MiB: on the old source both died at the copy's
16 MiB allocation, now 29.4 of 30.4 MB and 34.3 of 35.1 MB. The reservation census names
`shared_raster(` as a site, so the five reservations moved behind it keep their readings.

**The witnesses** (release survey, four threads, peak RSS): GS-696257-0 1407 → 1410 MiB, 1161228
2502 → 2496, PDFBOX-1350-0 2115 → 2100. Against the brief's premise, the copies did not set them:
GS-696257's photograph is a DCT frame, whose copy stays; the others are resident rasters (ADR 6311).

**The figure stays 1 GiB**; its comment names what a decode holds beyond its raster (ADR 6349).
Raster plus plane would move `MAX_OUTLINE_BYTES`'s "a sixteenth", under the glyph walk's stamped
stages 1–4, so it waits for the DCT fix.

**Item 2.** At four bytes a declared sample, `examples/image_component_census.rs` puts images
of one component at 44 % of pdf.js's 2.9 GiB, 53 % of every twentieth safedocs file's 169 GiB and
92 % of openpreserve's 50 GiB, mostly one-bit; PDFBOX-1350-0 is all `DeviceGray`. `Image` is built
at about seventy places in 41 files and 12 crates, more than a round; ADR 6349 ends with its design.

**Walk and ledger.** Stage 3 of `how-a-page-lands-on-the-screen.md` re-read whole (it rests on
`content/`); nothing in it changed; stamped. No row moved: §8.9.6.3 stays `implemented`.

**Gates.** A first `final.sh` failed clippy, windows and conformance on this round's own lines. The
run on the final source (`-p pdf-model`, clippy also `-p conformance`; stamps equal): fmt 0, clippy
0, bins 0, windows 0, nextest 0 (3510 passed, 24 skipped; audit diff 0 against 0), doc 0,
model_corpus 0, raster_golden 0, drawn_while_read 0; conformance 100 on this paragraph unwritten
alone, then 0 (537 passed).

**Left, in order.** (1) Item 2, by ADR 6349's design. (2) The headroom to raster + plane, with the
glyph walk's stages 1–4. (3) The rest of ADR 6349's count beside the raster. (4) The witnesses'
peaks, by a heap profile. (5) The census capped at `MAX_SAMPLES`, so tika's share reads.
