# 2519 — The windowless printer writes native XPS, and rasterises only what XPS cannot hold

2026-12-03, worked in the worktree `pdf-viewer-lane6` on main at `69988894d`. The owner's A1762:
"I would prefer no rasterization but using the XPS API "correctly"", and of printing: "be extra
careful that what we print is correct".

- **RFC 0017 revised** (summary, §3.3, §3.5, §3.8, §4, §6, §7, §8, §9; status accepted). Native
  XPS 1.0 written from the print display list is the route; §3.5 maps the list's constructs onto
  ECMA-388 (first edition, June 2009, read from Ecma's published PDF) as exact, constructed or
  fallback, with a v3 (XGC) column and prices against §2.3's table. The PNG-band raster is
  `--raster` and the per-element, per-region or per-page fallback, each named in the report.
- **Measured first**, by a census of `pdf_render::Command`: glyphs reach the list as outlines with
  no font or glyph id, colours as straight sRGB-like RGBA, images as RGBA8, ramps pre-sampled,
  blending in device RGB unless a group states a blending space, overprint as a blend mode, and
  transfer functions applied after compositing. Each fact decided a row of the table.
- **ADRs 4421 to 4428**: the route (4421); text over fonts rebuilt from the oracle's outlines,
  glyph paths until then (4422); strokes and clips, including §8.4.3.5's bevel against ECMA-388
  section 18.6.7.3's clipped miter (4423); shadings (4424); transparency (4425); colour, images and
  transfer functions (4426); fallbacks named (4427); check 3 read back on Linux and printed to
  "Microsoft Print to PDF" in CI, phases, licence (4428). ADR 4339 amended for the XPS route.
- **Q1835** asks native colour and JPEG pass-through, each with a recommendation.
- **Phase 1**, two of three items, each test written and seen failing first:
  - check 1 reads a toggling button's drawn appearance state (`AnnotationMarks::state`, threaded
    from Table 170's selection through `annotation::Appearance`). Three fixtures; two existing
    button tests changed from "no fields" to the states' verdicts. Before the change the three
    failed; after, 19 of 19 pass.
  - `Reply::PrintPage` carries `fields` across `viewer-confined`; the new round-trip test did not
    compile before (no such field) and passes after.
  - ADR 4337's silent-job refusal is left for `print-job`, the first silent route.
- **Ledger**: §12.7.5.2.3 and §12.7.5.2.4 stay `implemented`, each with a print-intent sentence and
  the fixtures as tests.

**Gates.** `cargo fmt --check` exit 0 and clippy `-D warnings --all-targets` exit 0 (`pdf-model`,
`viewer-core`, `viewer-confined`). The workers build exited 0. Nextest of those three with `viewer-host`,
`pdf-transform` and `pdf-archive` ran 6735 tests, all passed (exit 0), no difference from
`expected-failures-current.json`. Rustdoc `-D warnings` exit 0, `fuzz` `cargo check --bins` exit 0, the
launch walk 37 figures banded and 0 outside, and `cargo test -p conformance` passed with this paragraph written.

Left, in order: phase 2's first round (RFC 0017 §6); the silent-job refusal; `print-windows`.
