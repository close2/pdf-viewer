# 2562 — A glyph run prints its text under native colour

2026-12-06, `pdf-viewer-lane6` on main at `68b0f1cef`: Windows CI runs 47613425610 and 47617882761
printed `iccbased-colour.pdf`'s line white under `--native-colour` (RFC 0017 section 0's one
failure never accepted), while its rectangle in the same profile printed within a level.

- **The premise did not hold.** The package, written on Linux by `quorra-print --dry-run`, fills the
  `<Glyphs>` run with the same text the `<Path>` gets, `ContextColor ../Metadata/0.icc
  1,0.1,0.5,0.2`. ECMA-388 (fetched, first edition) read against it: section 15.2 lists the
  `<Glyphs>` `Fill` among a context colour's places, both attributes are `ST_RscRefColor`, the part
  is a Required Resource [M2.10] of the ICC content type, decimals [M8.14], three channels [M8.17],
  a version 2 display profile [M8.13] [M8.58]. No producer clause is broken; the print breaks the
  consumer's [M8.44]. MuPDF draws the run green (evidence only). Whether the colour is lost in the
  XPS print path or in this tree's reading of the driver's PDF the log cannot say: nothing was kept.
- **The fix (ADR 4725)**: under native colour a glyph of a run is filled with the oracle's sRGB, its
  own reason `ColourAsSrgb::GlyphRun`, checked before the profile's verdict; a glyph written as a
  `<Path>` keeps its profile. The cost, said in the ADR: run text, CMYK black under an intent
  included, is the oracle's conversion, not the device's.
- **CI**: the print loop checks all eight documents before failing and names each failure; each
  fixture, its `--dry-run` package and the printed PDF are kept as the `print-check` artifact.
- **Tests**: `print-job` `native_colour`'s glyph-run test over an `ICCBased` line and a `DeviceCMYK`
  line under an intent (failed first with `ContextColor` in the run's `Fill`); `print-windows`'
  library tests now expect the kept glyphs, and two new fixtures name the other text routes: a
  Type 3 line in `ICCBased` (two `a`s a run, kept sRGB; `b`'s fills paths, sent) and a
  pattern-filled line (nothing marked), in the library and the command-line tests.
- **Ledger**: no row moves (ECMA-388 has none; §8.6.5.5 is the renderer's).

**Gates.** Over `print-job print-windows viewer-core viewer-ffi viewer-confined`: fmt 0, clippy
`-D warnings --all-targets` 0, msvc clippy of `print-job print-windows` 0, the gnu lint 0; nextest
`-j 8` 1 161 passed, 6 `viewer-ffi` window tests failed on unbuilt `pdf-media-worker` and a stale
`quorra-transform-worker`, all 7 of that filter passing once built (manifest: none); rustdoc
private 0; `fuzz` 0; conformance 0 (its records test after this paragraph was written).

**Left**, in order: the CI run's answer for all eight documents; once a `print-check` artifact holds
a printed PDF, read where a run's `ContextColor` was lost (ADR 4725's reopening); a pattern-filled
line is written as marks with no text layer (`runs` takes solid fills only); Type 3 glyph `b` of
two fills prints without text (ADR 4570).
