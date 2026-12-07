# 5030 — A probe prints a run filled with its tiled brush

Session 2603. Status: **accepted** (a probe, not the product route). ADRs 4745, 4877, 4898, 4981;
ECMA-388 sections 12.1, 13.4 and 18.5.

## Context

ADR 4981 paints a tiled glyph with a `<Path>` and carries its text in ADR 4898's trace run, because
Windows printed a run's text and none of its gradient brush (CI run 47771875350), and nothing said a
visual brush fares better. Section 12.1 lets a `<Glyphs>` element's `Fill` be any brush, so one run
whose `Fill` is the tiled brush would carry text and paint at once and drop the trace and the path.
Whether the driver paints such a run is a fact about the driver, so it is asked of the driver.

## Decision

1. `print_job::xps::Options::tiled_brush_in_runs`, off by default and reached by no command line:
   each tiled glyph is a `<Glyphs>` run of its own with no `Fill` attribute and a `<Glyphs.Fill>`
   holding the same `VisualBrush`, its `Transform` the pattern matrix into the run's own space
   (the run's `RenderTransform` inverted, multiplied wide as ADR 4981 point 4's maps are). No path
   and no trace is written for it.
2. `xps::read` reads such a run: each glyph's outline is the region the brush fills, as a `<Path>`'s
   geometry is (the same `fill_tiled`), so the probe's package passes check 3's text half before it
   is spooled and its read-back is held to `PLACED_BOUND` on Linux (`tiled_glyphs`). A run filled
   with any other brush is still refused by name.
3. `print-windows`' `tiled_run_probe` example sets it through `PrintJob::set_tiled_brush_in_runs`,
   and CI's step "Probe whether a run filled with a tiled brush prints" prints `tiling-text.pdf`
   with it and runs `printed_check` with the line. It reports and never fails the job.

## Consequences

The next round reads the step's `line … found` and `ink:` lines. `found true` with the ink kept
says a run's tiled brush prints, and the trace and the path may be dropped for tiled glyphs by an
ADR that says so; anything else keeps ADR 4981's construction, now with the evidence behind it.
