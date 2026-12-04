# 2531 — The XPS writer draws gradients, writes the same bytes, and a silent job refuses

2026-12-04, worktree `pdf-viewer-lane6` on main at `47774d3f4`. RFC 0017 §6's phase 2, fifth slice.

- **Bound, then gradients (ADR 4509).** Two values under one level apart round at most one apart;
  eight-bit stops cost at most half a level anywhere (a convex combination), so re-stopping takes a
  quarter (`gradient::STOP_TOLERANCE`) and ADR 4448's one level holds unchanged. ADR 4424's 1/255
  could reach one and a half; 1/510 reaches one exactly, where halves round two apart. A ramp of at
  most 100 stops is written whole; one alpha is the path's `Opacity`. Axial: the end point is the
  foot of the perpendicular in the list's space (ECMA-388 section 18.3.2 step 8 measures after every
  transform). Radial: nested families to their apex, shrinking ones read backwards; cones are
  `Construct::Shading`, ramps past 100 stops the new `Construct::GradientStops`. `xps::read` reads
  both brushes back. Nine fixtures in `tests/gradients.rs`, shear, alpha and every `/Extend` among them.
- **Same bytes (ADR 4510).** Two causes: shared outlines of one length kept a `HashMap`'s seeded
  order, and each font's GUID was salted with `GlyphMark::font`, an address. Sorted by digest;
  salted by the font's place. Plant: the tiebreak removed fails the nine-write test.
- **One image part (ADR 4511)**, keyed by the part's bytes across pages.
- **Silent refusal (ADR 4512).** `PrintPage::annotations_lost` (across the confined protocol too)
  and `losses()`; `print_job::job::decide`; no level in a silent job refuses, `warn` prints and says.
  `print_xps_read_back --restrictions=…` exits 5 naming each loss.
- **Samples, 300 dpi**, two runs each, every pair byte-equal in size (package; read-back max, inked
  lost; none holds a loss or a gradient):

| sample | PNG only | `--jpeg-passthrough` |
|---|---|---|
| SampleTransparent | 0.197 MB; 0, 0 | 0.197 MB; 0, 0 |
| price | 0.501 MB; 1, 0 | 0.388 MB; 1, 0 |
| eog-1200dpi | 4.63 MB; 0, 0 | 4.63 MB; 0, 0 |
| ausgabe1-evince | **1.98 MB** (3.14 before); 1, 0 | 1.98 MB; 1, 0 |

- **Trap candidate.** A step on a pixel centre (radius 5 about (110, 55), 150 dpi) fell both ways.
- **Fuzz**: a `gradients` seed for `xps_read`. **Ledger**: no row moves (§8.7.4.5.3, §8.7.4.5.4,
  §12.5.3 are `implemented`).

**Gates.** fmt 0, clippy `-D warnings --all-targets` 0, rustdoc 0 (`print-job`, `viewer-core`,
`viewer-confined`); workers 0; nextest `--lib --bins --tests` 967 passed, no manifest difference;
`fuzz` 0; `cargo test -p conformance` 0.

**Left**: Type 3 glyphs as runs; a repeated PNG keyed before encoding; `print-windows`' silent mode
calling `decide`; function-based, sampled and mesh shadings as brushes.
