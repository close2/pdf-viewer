# Q2109 — Should a tiled path print as its brush, which Microsoft Print to PDF rasterises?

Asked by round 2611 (ADR 5093). Nothing is blocked: a tiled path prints as the oracle's tiles, as
vectors, and its brush is written only where a job asks for it.

## The situation

A path filled or stroked with a tiling pattern (ISO 32000-2 §8.7.3) can be written two ways, both
ECMA-388 markup and both placed where §8.7.3.1 says: as its outline under a tiled `VisualBrush` of
the cell (section 13.4), or as each tile the interpretation drew, clipped to its cell. CI's ring
of 819 tiles is a 3.5 KB package as a brush and a 26 KB one (a 300 KB page part) as tiles.
Microsoft Print to PDF prints the tiles as 819 vector cells (23 KB), and the brush as one image of
the ring at 600 dpi (605 KB), in the right place (ADR 5093). The owner's A1762 prefers XPS's own
constructs over a raster, which the brush is; the raster is the consumer's choice, not ours.

## The question

1. Keep the tiles by default (what is built): the printed PDF holds vectors, the package is larger.
2. Write the brush by default once check 3 reads a printed image as the oracle draws one reduced:
   the smaller package, the consumer's choice of raster.
3. As 2, but only for a queue that is not a PDF printer.

Recommended: 1. A printer rasterises either way, and the tiles are what a PDF printer keeps as
drawn; the package's size is what the brush buys, and no page has yet been too large as tiles.
