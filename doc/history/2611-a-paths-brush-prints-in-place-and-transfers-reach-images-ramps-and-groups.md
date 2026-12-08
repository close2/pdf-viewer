# 2611 — A path's brush prints in place, and transfers reach images, ramps and groups

2026-12-08, `pdf-viewer-lane4`, branch `round-2611` on `bb83d0d62`. Record 2607's Left and record
2595's transfers.

- **The brush re-asked** (ADR 5093): run 47949478885's kept print, measured by blob centroids at
  600 dpi, holds the package's lattice to 0.004 px a tile and 0.33 pt anywhere; it matches run
  48073884458's passing tiles print within 0.26 pt. The 1 % "drift" was Table 74's snap at the
  job's grid read against a 288-dpi oracle; the 0.865 is check 3 drawing the driver's 600-dpi image
  of the brush at 72 dpi (moiré), reproduced with `printed_check` on Linux. Default stays off
  (Q2109). The probe: `tiled_path_probe`, fixtures `tiling-ring-16`/`-16.33` (`TilingType` 2), and
  a new print-windows CI step that reports.
- **Mixed-mitre tiled stroke** (ADR 5095): a canvas whose `OpacityMask` is the outline over a cover
  two device pixels past it that the brush fills; the reader reads it as the tiles in one masked
  group. `tiled_strokes` reads back within the level (failed first: the reader refused it).
- **Transfers** (ADR 5094): opaque images (samples through the oracle's tables, no JPEG
  pass-through), axial and radial ramps (stops through the map) and groups of alpha one join ADR
  4965's page; meshes, function shadings, masks, blends and alpha keep the page. Soft masks' `/TR`
  stays ADR 4927's raster mask, the bounded statement. `stated_constructions` gains four tests.

**Gates.** Over `print-job print-windows`: fmt 0, clippy `-D warnings --all-targets` 0, the gnu
lint 0, msvc clippy 0, worker bins 0, rustdoc private 0; nextest of those with `viewer-core
viewer-confined viewer-ffi` 1 342 of 1 342; conformance 0. Fuzz not owed: no public type changed.

## Trap

A drift read against an oracle drawn at another resolution is Table 74's snap, not the consumer:
measure a printed lattice against the package that placed it first.

## Left

CI's probe step's reading; check 3 reading a printed image as the oracle draws one reduced;
Q2109; a mesh's colours through a page's transfer.
