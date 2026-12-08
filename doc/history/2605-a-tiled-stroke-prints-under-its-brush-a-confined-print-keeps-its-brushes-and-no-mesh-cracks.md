# 2605 — A tiled stroke prints under its brush, a confined print keeps its brushes, and no mesh cracks

2026-12-08, `pdf-viewer-lane4`, branch `round-2605` on rounds 2598 to 2601, 2597 and 2603. Record
2603's Left 2 and 3 and record 2595's Left 3.

- **Tiled strokes** (ADR 5045): `TiledFill` widened — `part: TiledPart`, `Fill(rule)` or
  `Stroke { stroke, shape }` — rather than a record of its own, since §8.7.2 makes a pattern one
  colour for either operator and the writer states both in one order; `TilingMark::region_clip` is
  `Option` (a stroke's tiles are inside the clip in force). Paths' and glyphs' strokes record under
  `Purpose::Print`; a glyph's fill record is set aside while its stroke records. The writer checks
  the range is one group shaped by an alpha mask stroking the record's own outline, and writes the
  `<Path>` the solid stroke would be with the brush in `Path.Stroke` (ECMA-388 section 11.1.3); the
  reader reads it back as tiles in one group shaped by the stroke. Mixed mitres keep their tiles
  (1 480 pixels off, 52 levels, as an outline under the brush), as do strokes whose circles are
  elements of their own. Tests: `print-job` `tiled_strokes` (two failed with the stroke route off),
  `pdf-model` `print_tiled_fills` (three new).
- **The protocol** (ADR 5046): a marked page's cells in its body, outlines interned, records after
  the marks; a range past the list, a cell past the body, a lattice of no step refused by name
  (`a_print_page_carries_its_tiling_records_across`, `a_hostile_tiling_record_is_refused_by_name`).
- **Mesh corners** (ADR 5047): a corner on another triangle's side (within 10⁻⁴ of its length) is a
  point of it, found by walking from its ends; the pieces exchange crossings. `meshes.rs`' new test
  read two paper pixels before. RFC 0017 section 3.5's tiling and mesh rows restated.

**Gates.** Over `pdf-render pdf-model print-job viewer-confined viewer-core`: fmt 0, workspace
clippy `-D warnings --all-targets` 0, the gnu lint 0, msvc clippy of `print-job` `print-windows` 0,
worker bins 0, rustdoc private 0, fuzz 0; nextest (with render-cpu, render-raster, print-windows,
viewer-host, viewer-ffi) 6 095 of 6 097 — two hand-built list messages misread a cells count on
every page, so the cells now ride a marked print page alone — then viewer-confined 149 of 149;
conformance 0 after this.

## Trap

`tools/wait.sh --start` refuses a log that exists, and a `--start` whose output went to
`/dev/null` hid the refusal: the wait after it read the old run's failure as the new run's. Name a
new log for every run and keep `--start`'s own line.

## Left

A mixed-mitre stroke under a tiled brush (why its outline reads back 52 levels off); a glyph
stroked alone carries no text (ADR 4495); a confined print using the crossed records end to end.
