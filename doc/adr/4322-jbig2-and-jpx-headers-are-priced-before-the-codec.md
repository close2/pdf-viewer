# 4322 — JBIG2 and JPEG 2000 headers are priced before the codec is asked

Session 2494. Status: **accepted**. Context: audit 2493 Y03; ADRs 1333, 0014 (the codecs); ISO/IEC
14492 7.4.1, 7.4.4.1, 7.4.5.1; ISO/IEC 15444-1 A.4.2 Table A-5, A.5.1, B-5.

## Context

`hayro-jbig2` allocates one 32-bit value a cell for a halftone region's grid (6.6.5, C.5) before it
checks anything. `HGW` × `HGH` is capped only by its two 32-bit fields, so a segment of a few dozen
bytes can ask for 16 GiB and more. The same holds for a region's bitmap and a pattern dictionary's
collective bitmap. `hayro-jpeg2000` collects one tile for each tile of the `SIZ` grid before it reads
a tile-part. A grid of 1 × 1 tiles is 2^26 of them. A failed allocation aborts the process that makes
it, which is not a refusal anyone can report. Where the codec runs in the confined renderer, it
ends the renderer.

## Decision

`pdf-sandbox` reads those headers itself and refuses first, in a sentence that names the bound, as
`jpeg::frame_header` already does for a JPEG frame:

- **JBIG2**: a walk over both streams' segment headers. A region's segment information past
  `MAX_PIXELS`, a halftone grid past `MAX_SAMPLES` cells, and a pattern dictionary's
  (`GRAYMAX` + 1) × `HDPW` × `HDPH` past `MAX_PIXELS` are refused. The walk stops at 7.2.7's unknown
  length, which only an immediate generic region may state. What follows such a region is the
  codec's to bound.
- **JPEG 2000**: the `SIZ` grid's tile count, ⌈(`Xsiz` − `XTOsiz`) / `XTsiz`⌉ × ⌈(`Ysiz` −
  `YTOsiz`) / `YTsiz`⌉, past 65 535. Table A-5 states `Isot` over "0 — 65 534", so a tile that the
  codestream cannot index can carry no tile-part. That bound is the standard's, not a chosen one.
  The codestream is found raw, or in the first `jp2c` box.

## Consequences

The audit's other half, a running sum of region bitmaps, is not built here. The codec frees a
region's bitmap once it is composed onto the page, so a sum taken from the headers prices memory
that is never held at once. It would refuse a page of many full-page regions that decodes in
bounded memory. The fork is where a true running bound belongs.
