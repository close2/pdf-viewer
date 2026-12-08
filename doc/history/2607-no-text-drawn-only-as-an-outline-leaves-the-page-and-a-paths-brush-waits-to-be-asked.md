# 2607 — No text drawn only as an outline leaves the page, and a path's brush waits to be asked

2026-12-08, `pdf-viewer-lane4`, branch `round-2607` on rounds 2598 to 2601, 2597, 2603, 2604 and
2605. Record 2605's Left 1 to 3, and the coordinator's CI run 47949478885 (`tiling-fill`).

- **Stroked text** (ADR 5061): `GlyphMark::stroke` names the path a glyph's stroke strokes and
  `GlyphMark::filled` whether its mode fills; every glyph of an outline font a mode paints is marked,
  and `UnmarkedGlyphs::stroked` is gone. The writer states the text once: by the fill's run, else
  as a trace beside the stroke (solid, shaded, tiled under its brush), else at the page's end inside
  the stroke's clip (a stroke in a region, or one that kept its tiles). Tests: `viewer-core`
  `print_stroked_text` (five failed with the route planted off), `print-windows` `stroked-text`
  dry run and CI row, `pdf-model` `print_tiled_fills`.
- **Windows' tiled ring** (ADR 5062): printed tiles drift about 1 % of the distance across the page
  against the oracle's; a path's brush is now `Options::tiled_paths_as_brushes`, off by default.
- **Read-back** (ADR 5063): a confined print at 150 dpi read back 38 levels off — the reader drew
  tiles the interpretation's scan drops, and missed the span's outer cells. `reach.rs` moved to
  `pdf_render::lattice_reach` and the reader asks it.
- **Mixed mitres** (ADR 5064): the 52 levels are the reading — a brushed fill is read as tiles under
  an anti-aliased clip, the oracle shaped a stroke's tiles by a mask; planted as a shaped group it
  read back within one level, and every fill so read failed. Keeps its tiles.
- **The confined print**: `confined.rs` crosses the tiling records and stroke marks and reads a
  tiled, stroked page back within the placed bound.

**Gates.** Over `pdf-render pdf-model print-job viewer-confined viewer-core print-windows`: fmt 0,
workspace clippy `-D warnings --all-targets` 0, the gnu lint 0, msvc clippy of `print-job`
`print-windows` 0, worker bins 0, fuzz 0, rustdoc private 0; nextest (with render-cpu,
render-raster, viewer-host, viewer-ffi) 6 107 of 6 109 — two `tiled_glyphs` cases the reader's
narrower cell box broke, so it is the viewport (ADR 5063) — then `print-job viewer-core
viewer-confined print-windows` 1 187 of 1 187, their clippy, msvc clippy and fmt 0; conformance 0.

## Trap

A test probe's `std::fs::write(...).ok()` became `let _ = (...).ok()` under a sed and failed to
compile at a load of 190, costing a ten-minute build; edit a probe with the editor, not a regex.

## Left

A probe printing one ring at steps of 16 and 16.33 units through the Windows driver (ADR 5062);
a mixed-mitre stroke stated as an `OpacityMask` of its outline over a brushed canvas (ADR 5064).
