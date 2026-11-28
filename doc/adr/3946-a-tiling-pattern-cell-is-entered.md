# 3946 — A tiling pattern's cell under the region is entered, or the page is refused

Session 2329. Status: **accepted**. Context: ADRs 1363, 1196, 3945; review 2324 finding D01;
ISO 32000-2 §8.7.3.1, Table 75, §12.5.6.23.

## The decision

When a path painted with a PatternType 1 pattern meets the region, the walk computes the tiles
(the cell's `/BBox` at whole multiples of `/XStep` and `/YStep`, under the pattern matrix and the
parent stream's base) that meet the painted area, which is the path's box narrowed by the clip.
It then enters the cell at the tiles that also meet the region (`redact/tiling.rs`).

- **A cell drawn once in the painted area** has the samples of its images under the region
  destroyed in place, like a page's. Its own paths meeting the region, or an image that something
  else also draws, would need the cell rewritten for this page. This removal does not rewrite a
  cell, so the page is refused by name.
- **A cell drawn in more than one tile** whose image meets the region refuses the page. One image
  object cannot be destroyed under the region and also kept in the tiles outside it. A cell that
  holds only paths is the repeated pattern itself, so it is kept: the tiles outside the region
  show the same marks.
- **A cell showing text, an inline image, a shading or a form** under the region refuses the
  page. The walk is held to the interpreter's placed codes, and a cell's text is not among them.
  The others would need the cell rewritten.

## The cost

Writing a per-page copy of a cell, as forms are copied in ADR 1363, is not built. A page whose
cell needs that copy is refused rather than written with the cell's marks behind the cut. A glyph
filled with a tiling pattern is not yet routed here. That is the first thing left.
