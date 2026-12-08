# 5109 — A `cmap` subtable's segments are read in `endCode` order

Status: **accepted and built** (`pdf_font::sfnt::repaired_cmap_order`, repair class
`font/sfnt-cmap-order`). ISO 32000-2 §9.9 Table 124, §9.6.5.4; ADRs 0052, 3565, 3569.

## Context

Round 2613 surveyed the fourteen `batch5` trackers no round had walked (366 documents). One page
drew wrong with nothing reported: `androidpdfviewer-12-0.pdf` (VSPDF.DLL, 2004) drew `How to Rea
Make a Living` where the file says `Really`, and `A Ea - -F` where it says `An Easy-to-Follow`.
Every one of its eleven embedded `TrueType` subsets carries (1, 0) and (3, 1) format 4 subtables
whose segments are out of order — `0001-0040 … 006A-00FF 0000-0000 FFFF-FFFF`, the `0000`
segment after the `00FF` one. The TrueType Reference Manual, to which Table 124 sends a
`/FontFile2`, lists the segments by increasing `endCode` so that a code is found by searching them,
and `read-fonts`' `Cmap4::map_codepoint` does a binary search: for `l` (0x6C) it steps past `0069`,
lands on `0000`, steps past that and ends at `FFFF`. Every code from `j` up reached no glyph, and
§9.6.5.4's next step, `post`, names this producer's glyphs by the Macintosh standard order
(identity indices), so nothing else found them either. A font that maps some codes is a font that
loaded, so no report fired. `poppler` draws the page whole.

## Decision

`repaired_cmap_order`, the fourth of `repaired_font_program`'s repairs, puts a format 4
subtable's segments in increasing `endCode` order where they are out of it. **A segment is
self-describing** — its `startCode`, `endCode`, `idDelta` and `idRangeOffset` say which codes it
covers and which glyph each reaches whatever its place — so where no two segments overlap, the
order states no mapping and reordering changes none; it is `repaired_loca_order`'s argument one
table over. A moved segment's non-zero `idRangeOffset`, measured from its own word, changes by two
bytes a place, so it reaches the same `glyphIdArray` entry. Where segments overlap, or a segment's
start exceeds its end, the order would choose between two statements, and the subtable is left as
written. The repair is logged as `font/sfnt-cmap-order` on the one channel (ADR 3565) and mapped
in `pdf-archive` beside the three `loca` repairs; the converter writes the program as read
(ADR 3569).

The text of the TrueType Reference Manual is not in `doc/md/`, so the sortedness rule is cited in
the code and not quoted.

## Consequences

- The witness draws `Really` and `An Easy-to-Follow Guide`. Its page still reports `/F12`, a
  separate defect of the file (a subset with no outline for the one code it shows).
- `examples/cmap_segment_order_census` counts the programs the repair reaches by running the
  repair itself, so the census and the repair cannot disagree about the population. Its counts
  are in the round's record (`doc/history/2613-*`), never here.
- A well-formed font costs one pass over each format 4 `endCode` array.

## What would change this

A subtable whose out-of-order segments overlap in a corpus document that a reference draws with
one of the overlapping readings would be evidence about a reading, and would be taken back to the
format's text, not to that reference.
