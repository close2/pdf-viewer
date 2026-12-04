# 2523 — The print job writes an XPS package of exact rows and reads it back to check it

2026-12-04, worktree `pdf-viewer-lane6` on main at `78f60787b`. RFC 0017 §6's phase 2, first round.

- **`print-job`**, a new crate (`#![forbid(unsafe_code)]`): `xps::write` states §3.5's exact rows —
  fills under both rules with cubics, clip chains as canvases (to ECMA-388 §18.2's 16), pens with
  caps, joins and dashes, `#FFRRGGBB` colour with alpha as `Opacity`, images as PNG of decoded
  samples, isolated `Normal` groups, alpha masks as `VisualBrush` opacity masks — with repeated
  outlines (glyphs) as shared `PathGeometry` resources. Everything else is the oracle's region or
  page, named in `Written::fallbacks`. OPC/ZIP by hand over `flate2` (ADR 4449); a Print Schema
  ticket from Table 147's `/NumCopies` and `/Duplex`. `xps::read` takes back only that vocabulary,
  under `Limits`; fuzz target `xps_read`. `check::read_back` draws both with `render-cpu`.
- **ADRs 4447–4450**: the shared vocabulary; the bound, one level a channel, derived from §15.2's
  eight-bit colour, and check 1 on the read-back as "every inked pixel kept" until glyphs hold text;
  the container; a clipped group whose alpha is shape is a region.
- **Measured first, then decided (4450).** The first read-back of `ausgabe1-evince` was the list
  command for command, yet 22 of 46 pages differed by up to 62 levels: four `/AIS` groups a page
  under alpha masks, whose clip `render-cpu` takes into the group as shape (ADR 0492) and a consumer
  cannot be told to.
- **Check 3's read-back, 300 dpi.** ADR 4340's 19 fixtures: every printed page written, read back,
  no fallback, 18 byte-equal and the list box within one level, every inked pixel kept. §2.2's
  samples, package against §2.3's *pdfwrite* / *zlib bands* columns:

| sample | package | fallback area | read-back |
|---|---|---|---|
| SampleTransparent | 0.20 MB (0.05 / 0.9) | 0 % | byte-equal |
| price | 0.72 MB (0.2 / 1.7) | 0.28 %, one unsmoothed image | ≤ 1 level |
| eog-1200dpi | 4.68 MB (0.1 / 6.8) | 100 %, the unsmoothed image past half the page | byte-equal |
| ausgabe1-evince | 25.5 MB (1.6 / 21.3) | 67 %: 29 pages and 5 regions of clipped `/AIS` groups, 6 regions past 16 canvases, 3 images | ≤ 1 level, all 46 pages |

  With those `/AIS` groups as vectors it was 10.2 MB and 17 %: that construction is 15 MB of it.
- **Ledger**: no row moves; no ISO clause gained or lost an implementation.

Left, in order: clipped `/AIS` groups as vectors (ADR 4450's question to `render-cpu`); the
unsmoothed-image enlargement (ADR 4426 point 3); rebuilt fonts and glyph runs; gradients and
luminosity masks; the element-sized fallback; the silent-job refusal; `print-windows`.

**Gates.** fmt 0 and clippy `-D warnings --all-targets` 0 (`print-job`, `viewer-core`); workers
0; nextest `--lib --bins --tests` of both 785 passed, no difference from the manifest; rustdoc 0;
`fuzz` `cargo check --bins` 0; `cargo test -p conformance` 0.
