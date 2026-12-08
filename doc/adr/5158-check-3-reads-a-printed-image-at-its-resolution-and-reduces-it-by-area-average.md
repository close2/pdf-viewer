# 5158 — Check 3 reads a printed image at its resolution and reduces it by the area average

Session 2619. Status: **accepted and built** (`examples/printed_check.rs`, `read_reduced`,
`averaged`). ADRs 0025, 5085, 5093; Q2109. ISO 32000-2 §8.7.3.1 Table 74, §10.7.4.

## Context

A path's tiled brush prints as the driver's raster of the region, one image at 600 dpi (ADR 5093).
Check 3 drew the printed PDF at 72 dpi, where that image is point-sampled: the moiré read
`tiling-fill` at 0.865 (run 47949478885) and 0.8646 (run 48109912868), and `tiling-ring-16.33` at
0.8777. The oracle reduces an image by area averaging — ADR 0025's recorded departure from
§10.7.4's point sampling (`pdf_render::Image::area_averaged`) — so a check that point-samples a
printed image does not read it as the oracle reads any image it draws smaller.

## Decision

Where the printed page holds a decoded image of at least 144 dpi and the job was not sent as a
raster (`--raster`, `--strips`), both pages are drawn at that image's resolution and each block of
`dpi / 72` pixels square is replaced by its mean (to 75 dpi from 600). Both pages are laid out on
the grid the job was, so Table 74's constant spacing (`snap_lattice`) is taken at the device scale
in the original as the driver took it in the print. `SIMILAR` stays 0.9.

## Consequences

- On run 48109912868's kept prints, read on Linux: `tiling-ring-16` 0.9959 → 0.9990,
  `tiling-ring-16.33` 0.8777 → 0.9903, `tiling-fill` 0.8646 → 0.9918. The low reading at 16.33 was
  the 72-dpi oracle snapping the step to 16 pixels against a print snapped at 600 dpi, not driver
  rounding. The fifty kept original and printed pairs of three earlier CI runs (47949478885,
  48073884458 and the run of `bb83d0d62`) all pass, each read with `printed_check` as CI runs it.
- ADR 5093's first condition for turning path brushes on is met; the second is Q2109's answer,
  which has this evidence appended. The default is not changed here.
