# 2463 — XFA's layout tree is measured in `/DR`'s fonts and converted to the display list

2026-12-02, worktree `pdf-viewer-lane4`. Slice 1 of `doc/todo/78` section 4b, under the owner's
`doc/questions/A1607`. ADRs 4293 and 4294.

- **The host's fonts (ADR 4293).** `pdf_model::xfa::form_fonts::FormFonts` implements
  `xfa_form::layout::TextMetrics`: a typeface is the `/AcroForm /DR` font whose Table 120 `/FontFamily`
  and `/FontWeight` (else its `/BaseFont`) name it (XFA 3.3 page 21), loaded as the static half loads a
  `/DA` font; one `/DR` lacks is set in `LoadedFont::standard`'s stand-in and named (page 58); a
  character with no code is recorded. Failing first: three tests; planted (family not case-folded), two
  fail.
- **What the template reads for it.** `Font::colour` (page 734: black without a `fill`, white with an
  empty one) and the `pageArea`'s `Medium` (pages 780–781); a medium with no edges is declined by name.
  Planted out (landscape ignored, empty fill black), three fail.
- **The conversion (ADR 4294).** `pdf_model::xfa::generated`: the page the medium's size, each text run
  its glyphs at the layout's positions turned to y-up, in the font's colour, `invisible` not drawn;
  `page_one` reads, merges, lays out and converts. Four tests from XFA 3.3's pages and §9.2.4's widths;
  the y-flip planted out, one fails. In `pdf-model`, which already depends on `xfa-form`, `pdf-font` and
  `pdf-render`. Nothing on the launch path calls it; ADR 4294 says what switches it on.
- **The layout asks for a font only where text is set.** Every empty field loaded its face, 20 ms of
  `xfa_bug1716047`'s every layout; a test, planted back, fails.
- **Page one priced** (`examples/xfa_page_one_cost.rs`, ADR 4294's table): the conversion about 0.12 µs
  a glyph, the layout's first run the faces' loads (11.5 to 43.7 ms for one embedded 980 KB TrueType),
  the read and merge still what does not fit (ADR 4099). Every sampled root flows, so layout and
  conversion are floors.

Ledger: no row moves; Annex K's rows are `implemented`, and nothing a page draws changes.

**Gates.** Over `-p xfa-form -p pdf-model -p pdf-formcalc -p pdf-script -p pdf-script-worker -p
pdf-transform -p viewer-core -p viewer-host -p conformance`: fmt 0; the four workers' `--bins` 0;
clippy `-D warnings --all-targets` 0 after three lint fixes; nextest `--lib --bins --tests` 6853 of
6855, the two failures this round's own (three census defaults unmarked, this record), both fixed;
rustdoc of `xfa-form` and `pdf-model` 0 after one private link; fuzz `cargo check --bins` 0; `cargo
test -p conformance` 0; the counted launch 0: 37 figures banded, 0 outside.

Left, in order (`doc/todo/78` section 4b): `para` and line breaking; flowed layout; content-area
filling and pagination; drawing, each undrawn construction declined by name; the switch, wired beside
the bring-up with the `imm1344e` row's memory band retaken; scripts through data.
