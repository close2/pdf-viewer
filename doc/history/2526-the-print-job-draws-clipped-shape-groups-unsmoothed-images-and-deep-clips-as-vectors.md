# 2526 — The print job draws clipped shape groups, unsmoothed images and deep clips as vectors

2026-12-04, worktree `pdf-viewer-lane6` on main at `2927040bf`. RFC 0017 §6's phase 2, second slice.

- **Clipped `/AIS` groups (ADR 4469).** Where every element of an isolated group whose alpha is
  shape is painted under a chain through the group's clip, §8.5.4's two clips are one set, so the
  group is written without its own: both the oracle and a consumer compose the clip once, per
  element. Two elements on one edge pixel pass the clip's coverage there, which the oracle's `min`
  takes back (28 levels on the test's fixture), so the elements' pixel boxes must not meet; else,
  or with an element outside the clip, ADR 4450's region. No group of the samples meets.
- **Unsmoothed images (ADR 4470, superseding ADR 4426 point 3).** §10.7.4 decides each pixel of a
  magnified `/Interpolate false` image, so a whole-factor enlargement still leaves a consumer's
  filter on every sample boundary. The image is written as the oracle's own pixel-centre samples
  (`render_cpu::unsmoothed_on_device`, `centres::draw`'s choice made public) at whole job pixels,
  under its unit square as a clip; any placement.
- **Downsampling (ADR 4471).** An image finer than the job is `Image::area_averaged` first.
- **Clip nesting (ADR 4472).** A run of rectangle clips each inside the last is its innermost.
  Measured first: merging crossing rectangles into their intersection lost 557 inked pixels of
  `ausgabe1-evince` page 14 by up to 102 levels (a corner's product against ADR 0280's smallest
  coverage), so only nested runs merge.
- **Read-back, 300 dpi**, package / fallback area / largest difference, no inked pixel lost anywhere:

| sample | 2523 | after 1 | after 2 | after 3 | after 4 |
|---|---|---|---|---|---|
| SampleTransparent | 0.200 MB, 0 %, 0 | same | same | same | same |
| price | 0.722 MB, 0.28 %, 1 | 0.721, 0.28 %, 1 | 0.721, 0 %, 1 | 0.721, 0 %, 1 | 0.721, 0 %, 1 |
| eog-1200dpi | 4.68 MB, 100 %, 0 | same | 4.63, 0 %, 0 | 4.63, 0 %, 0 | 4.63, 0 %, 0 |
| ausgabe1-evince | 25.5 MB, 67 %, 1 | 5.63, 2.69 %, 1 | 5.02, 0 %, 1 | 5.02, 0 %, 1 | 5.01, 0 %, 1 |


  Columns 1–3 predate step 1's pixel-box condition; column 4 has it. Step 1 also removed every
  region past sixteen canvases (the chain was written twice), so step 4 is held by its test alone.
- **Tests** (`tests/read_back.rs`, six): each plant of the old construction fails — the blit clip
  by 30 levels, the source grid by 25, no merging by a `NestedTooDeep` region.
- **Ledger**: no row moves; §8.5.4, §8.9.5.3, §11.6.4.3 implemented and §10.7.4 departed already.

**Gates.** fmt 0, clippy `-D warnings --all-targets` 0, rustdoc 0 (`print-job`, `render-cpu`);
workers 0; nextest `--lib --bins --tests` 312 passed, no manifest difference; `fuzz` 0;
`cargo test -p conformance` 0. Left: rebuilt fonts and glyph runs; gradients and luminosity masks;
the element-sized fallback; the silent-job refusal; `print-windows`.
