# 5093 — A path's brush prints in place, and the check reads the driver's raster of it

Session 2611. Status: **accepted**. Re-asks ADR 5062 after ADR 5083; the default stays off.
ISO 32000-2 §8.7.3.1, Table 74; ECMA-388 sections 13.4 and 18.7.

## Context

ADR 5062 suspended a path's tiled brush on CI run 47949478885: `tiling-fill` printed at structural
similarity 0.865, its tiles read at 288 dpi as moved from the oracle's by about one part in a
hundred. ADR 5083 asked whether that drift was the clip `Transform` the driver drops. It was not:
the brush's own cell clip in that package carried a `Transform`, and a dropped one would have
printed nothing, not moved tiles.

Measured from that run's kept files (blob centroids of the blue squares at 600 dpi, fitted to a
lattice): the printed lattice is (98.996, −24.749) and (−24.750, −98.993) pixels, the package's
brush `Transform` (0.99, 0.2475, −0.2475, 0.99) at 600 dpi to four thousandths of a pixel, every
square within 0.33 points of where the package puts it. The 0.99 is Table 74's constant spacing
taken at the job's device grid (`snap_lattice`); an oracle drawn at 288 dpi snaps differently,
which is the one part in a hundred ADR 5062 read. Run 48073884458's tiles print of the same ring,
which held 0.99996, has every square within 0.26 points of the brush print's.

The 0.865 is the reading. The driver drew the brush's region as one 3359 × 2525 image at 600 dpi
(the tiles print as 819 vector cells), and check 3 draws the printed page at 72 dpi, where this
tree's image drawing samples the 600-dpi tiles without averaging them into the pixel: a moiré.
`printed_check` on the two kept PDFs reproduces 0.865 and 0.99996 on Linux.

## Decision

1. **No drift is left to the driver**: it places a tiled brush where ECMA-388 section 13.4 says.
2. **The default stays off.** Turned on, check 3's `tiling-fill` row would fail on its own reading,
   and the driver would hand the reader a raster where the tiles give vectors; which a print
   should prefer is Q2109's.
3. **The probe** (`print-windows`' `tiled_path_probe`, CI's new step, which reports and never
   fails): `tiling-ring-16` and `tiling-ring-16.33`, axis-aligned under `TilingType` 2 at steps of
   16 and 16.33 package units, and `tiling-fill`, printed with path brushes asked for. Alike
   similarities at both steps confirm the reading; a lower one at 16.33 alone would be the
   driver rounding the step.

## Consequences

`Options::tiled_paths_as_brushes` says this reason. What turns the default on: check 3 reading a
printed image as the oracle draws one reduced (an area average at 72 dpi), and Q2109's answer.
