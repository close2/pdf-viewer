# 2527 — The print job writes text as glyph runs over fonts rebuilt from the oracle's outlines

2026-12-04, worktree `pdf-viewer-lane6` on main at `d357f515b`. RFC 0017 §6's phase 2, third slice.

- **Side table (ADR 4477).** Under `Purpose::Print` the interpreter records each glyph it fills
  (`pdf_render::GlyphMark`: the shared outline, the transform, font, code, advance, readback).
  `PrintPage::glyphs` carries it; the confined protocol does not yet.
- **Rebuilt font (ADR 4478).** `print_job::xps::font`: an `OTTO` font of the nine required tables,
  unhinted Type 2 charstrings of the list's cubics at a power-of-two units per em in 16.16, so every
  coordinate crosses bit for bit; one per PDF font, subset per job; `cmap` only where a glyph always
  read back one character; `fsType` Preview & Print, obfuscated (ECMA-388 §9.1.7.3) and named by a
  Restricted Font relationship (§9.1.7.4). The reader reads only that layout, under `Limits`.
- **Runs (ADR 4479).** One linear part, one font, colour and clip; em size the power of two nearest
  √|det A|; each origin within 10⁻⁴ device px of the list's; text in §12.1.3 clusters.
- **What stays a path (ADR 4480)**, counted in `Written::glyphs`: open or oversized outlines, full
  fonts, non-solid or masked fills, fills in regions. Type 3, stroke modes and clip modes are not in
  the table and stay as ADR 4422 point 3 has them. None occurred below.
- **Check 1 on the read-back (ADR 4481).** `read_pages` returns each glyph's text and centre;
  `check::text_kept` reads each text field out of the runs inside its widget box. ADR 4340's 19
  fixtures pass it and the ink check; planting no `UnicodeString` fails it, an unflipped y fails the
  bound by 229 levels.
- **Samples, 300 dpi** (package / fallback / largest difference / inked lost; runs):

| sample | 2526 | 2527 | glyphs in runs, as paths |
|---|---|---|---|
| SampleTransparent | 0.200 MB, 0 %, 0, 0 | 0.197 MB, 0 %, 0, 0 | 36, none |
| price | 0.721 MB, 0 %, 1, 0 | 0.501 MB, 0 %, 1, 0 | 15 411, none |
| eog-1200dpi | 4.63 MB, 0 %, 0, 0 | 4.63 MB, 0 %, 0, 0 | 0 (no text) |
| ausgabe1-evince | 5.01 MB, 0 %, 1, 0 | 3.14 MB, 0 %, 1, 0 | 53 046, none |

  The samples hold no fields; check 1 on text is held by the fixtures.
- **Fuzz**: `xps_read` gains a glyph-run seed (`examples/xps_seeds`, `fuzz/seeds.sh`).
- **Ledger**: no row moves; ECMA-388 is not a ledger standard and no ISO clause changed state.

**Gates.** fmt 0, clippy `-D warnings --all-targets` 0, rustdoc 0 (`pdf-render`, `pdf-model`,
`viewer-core`, `viewer-confined`, `print-job`); workspace check 0; workers 0; nextest `--lib --bins
--tests` 4537 passed, no manifest difference; `fuzz` 0; `cargo test -p conformance` 0. Left: the confined protocol's side table; Type 3 glyphs as
runs (their own fonts); gradients and luminosity masks; the element-sized fallback; the silent-job
refusal; `print-windows`.
