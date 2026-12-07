# 2603 — A tiled path prints under its brush, and Windows is asked about a tiled run

2026-12-07, `pdf-viewer-lane4`, branch `round-2603` on rounds 2597 to 2601. Record 2597's Left, in
order (the owner's word: what we print must be correct, and text must never go missing).

- **The CI rows** (ADR 5029): `print-windows`' `tiling_text()` (36-point Helvetica under a
  `PaintType` 1, `TilingType` 1 cell) is CI's `tiling-text` row, held to `found true` and half the
  ink; `tiling_fill()`, an `f*` ring in a turned tiling, is the `tiling-fill` row. Linux dry-runs
  of both in `quorra_print`. The orchestrator pushes `ci/round-2603-1`.
- **The probe** (ADR 5030): `Options::tiled_brush_in_runs` writes each tiled glyph as a run of its
  own whose `Glyphs.Fill` is the brush in the run's space, no path, no trace; `xps::read` reads
  such a run, so the job's text half passes and Linux holds its read-back to `PLACED_BOUND`
  (`tiled_glyphs`). `tiled_run_probe` and CI's report-only step print `tiling-text.pdf` with it
  and run `printed_check` with the line.
- **Tiled path fills** (ADR 5031): `pdf_render::TiledFill` on `Interpretation::tiled_fills`,
  `PrintPage::tiled_fills` and `PageToWrite::tiled_fills`. A path's fill takes the glyph's flag
  (renamed `tiling_to_record`), and none is taken inside a running cell. `print-job`'s table holds
  glyphs and paths by first tile command; a path is its outline under its own rule filled with the
  brush, under ADR 4982's bound its tiles unsaid. Tests: `print-job` `tiled_fills` (two failed with
  the table emptied), `pdf-model` `print_tiled_fills`, `viewer-core`
  `a_path_filled_with_a_tiling_prints_as_the_path_under_its_brush`.
- **Strokes** not reached: a stroke's region is a shape mask the check refuses (ADR 5031 point 4).

**Gates.** Over `pdf-render pdf-model print-job print-windows viewer-core viewer-confined`: fmt 0,
workspace clippy `-D warnings --all-targets` 0, the gnu lint 0, msvc clippy of the print crates 0,
worker bins 0, rustdoc private 0, fuzz 0; nextest 5 376 of 5 376 (with render-cpu, render-raster);
conformance 0 after this.

## Trap

A `sed` renumbering an ADR across `crates/` also rewrote `15032` and `195032.104` in the EPSG
dataset (`pdf-model/src/geospatial/epsg/dataset.rs`). Renumber a citation by its words
(`ADR 5032`, `ADRs … 5032`), never by the bare number, and read `git diff --stat` for a file you
did not mean to touch.

## Left

The probe's reading from CI, and an ADR dropping the trace for tiled glyphs if it prints; tiled
strokes (glyphs' and paths') as a `Path.Stroke` brush from a record of their own; the confined
protocol carrying `TilingMark` and `TiledFill`.
