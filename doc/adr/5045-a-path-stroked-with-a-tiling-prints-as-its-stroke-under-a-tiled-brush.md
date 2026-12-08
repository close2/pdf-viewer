# 5045 — A path stroked with a tiling prints as its stroke under a tiled brush

Session 2605. Status: **accepted**. Builds ADR 5031 point 4; keeps ADRs 4981, 4982 and 4983. ISO
32000-2 §8.7.2, §8.5.3.2, §11.5.2, §11.6.4.2; ECMA-388 sections 11.1.3, 13.3, 13.4 and 18.6.

## Context

A stroke painted with a tiling pattern (a path's `S`, or a glyph's under §9.3.6's modes 1, 2, 5
and 6) is drawn as the tiles in one isolated group shaped by an alpha mask whose one command is the
stroke in white (ADR 0735): its region is a shape, not a clip, so ADR 5031's record could not name
it and a printed page kept every tile.

## Decision

1. **`TiledFill` widened, not a record of its own.** `TiledFill::fill_rule` becomes
   `part: TiledPart`, `Fill(rule)` or `Stroke { stroke, shape }`. §8.7.2 makes a pattern one
   colour whichever operator paints with it, and the writer states both in one order, the order of
   their first tile command, which one list keeps without a merge; a separate list would have added
   a field to every `PageToWrite` and every carrier for no reading the widened one cannot make.
   `TilingMark::region_clip` becomes `Option<ClipId>`: a fill's region clip, never `None`, or the
   clip in force at a stroke, whose tiles are drawn inside it. A glyph's stroke is recorded as the
   path its outline is in user space; a glyph's mark keeps its fill's record, which the stroke's
   recording sets aside and restores.
2. **The check.** A stroke's record is taken only where its range is one group at full alpha,
   `Normal`, isolated and not knockout, masked by `shape`, an alpha mask whose one command strokes
   the record's own outline (by pointer) with its own transform and stroke in opaque white, every
   element unmasked and inside the record's clip; and only where the stroke is one element: the
   solid stroke would be markup, its mitres are not mixed, and its §8.5.3.2 circles are not
   elements beside its figures (two elements would paint the brush twice where they overlap).
3. **The writer.** The `<Path>` the solid stroke would be (ADR 4893's pen, the thinnest line in
   device space) with the tiling's `VisualBrush` in `Path.Stroke` — section 11.1.3: "a brush, which
   is used to fill the borders according to the stroke properties" — placed in the element's own
   space; circles alone go in `Path.Fill`. The reader reads it back as the interpretation draws it:
   the tiles inside the clip, in one group shaped by the stroke.
4. **Mixed mitres keep their tiles.** ADR 4894's outline filled under a tiled brush read back with
   1 480 pixels off and a maximum of 52 levels where the solid outline reads back within one level;
   the stroke is the oracle's tiles until that difference is understood.

## Consequences

`print-job`'s `tiled_strokes` (two failed with the stroke route off), `pdf-model`'s
`print_tiled_fills` (stroke, `B`, a glyph's stroke and fill-and-stroke). A glyph stroked alone still
carries no text: ADR 4495 counts it, and no mark names a stroked glyph.
