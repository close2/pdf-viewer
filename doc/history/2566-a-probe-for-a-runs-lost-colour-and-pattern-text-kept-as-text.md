# 2566 — A probe for a run's lost colour, and pattern text kept as text

2026-12-06, `pdf-viewer-lane6` on main at `22bf9e6f0`. ADR 4725 fills a glyph run with the oracle's
sRGB under native colour and is reopened once a printed PDF says where a run's `ContextColor` was
lost; no CI print carried such a run since.

- **The probe (ADR 4745).** `print_job::xps::Options::context_colour_in_runs` (off by default) and
  `PrintJob::set_context_colour_in_runs`, reached by no `quorra-print` option and no C setter; the
  example `glyph_run_probe` writes the package and spools the job. A CI step that never fails prints
  `iccbased-colour.pdf` through it and keeps `glyph-run-probe.xps` and `.printed.pdf` in
  `print-check`. The new example `printed_colour` reads a printed PDF with `pdf-syntax` alone: each
  text-showing operator and path fill by fill space, colour and rendering mode. ADR 4745 holds the
  reading steps and what each answer means.
- **Pattern text (ADR 4746).** ECMA-388 section 12.2: "Any brush can be used." A glyph filled with a
  shading is a glyph of a run whose `<Glyphs.Fill>` holds the gradient or mesh brush a `<Path>`
  takes, moved into the run's space; the reader reads it back per glyph. A glyph joins a run only
  where its brush is the run's to the byte, so the fixture's line is 18 one-glyph runs. A tiling
  pattern stays its tiles (no paint to restate), counted `NotAGlyphFill`.
- **Fixtures (ADR 4747).** CI prints `type3-iccbased` and `pattern-text` under native colour
  (`printed_check`'s new `TEXT` argument holds the pattern line) and `multiplied` under
  `--no-fallback`, expecting status 5 and a `refused: fallback:` line.
- **Tests**: `print-job` `gradients` (axial and radial pattern lines are runs carrying "Quo", read
  back within the level; failed with the solid-only rule planted back), `native_colour`'s probe test;
  `print-windows`' library test now reads the pattern line's text.
- **Ledger**: no row moves (ECMA-388 is not ledgered).

**Gates.** Over `print-job print-windows viewer-core`: fmt 0, clippy `-D warnings --all-targets` 0;
msvc clippy of `print-job print-windows` 0; `platform-check.sh --lint x86_64-pc-windows-gnu` 0;
nextest `-j 8 --lib --bins --tests` of those and `viewer-ffi viewer-confined`, after the three
workers' `--bins`, 1 171 of 1 171 (manifest: none); rustdoc private 0 (after unlinking a private
item from a public module's doc); `fuzz` 0; conformance 0 (after this paragraph and an ADR path).

**The probe's answer** (CI run 47682067813): the run's text printed in mode 3 with no paint, so the
XPS print path drops a `ContextColor` run and ADR 4725 point 1 stands (ADR 4745, "The answer").

**Left**, in order: joining a pattern line's glyphs
into one run under a derived tolerance; a tiling-pattern glyph as a `VisualBrush` run.
