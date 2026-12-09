# 2658 — A filled field's font drawn from a bare CFF face is given the face fitted

2026-12-09, `pdf-viewer-lane6` on main d665de280.

- **The construction (ADR 5469)**: `stretch::bare_cff_outlines` writes the window's scale into a bare
  Compact Font Format program by ADR 2789's own charstring writer (`cff::with_outlines_scaled`, whole
  units for x, y as it was, no line that rounds to one point) and proves every glyph back through the
  bare reader the viewer draws such a face with. `fitted::outlines` sends `Format::BareCff` to it,
  `within_in_ems` reads a bare program's em off its `FontMatrix`, and `shipped_program::fitted_copy`
  fits both shipped formats: the copy goes under the producer's `Type1` dictionary as §9.9's
  `/FontFile3` `/Type1C`, unrenamed (the Foxit licence reserves no name), a descriptor measured off it.
- **The test that failed first**: pdf-model's
  `a_typed_value_in_a_bare_cff_da_font_at_widths_not_the_faces_embeds_a_fitted_copy` (Times at 400,
  Courier at 500, Symbol at 400) failed on the tree without the change with the claim `Removed`,
  `FieldFontNotEmbedded`, and passes after it: each typed glyph's program advance within 1/1000 of the
  width, its outline the window's through `fitted::draws_as_written`. ADR 4989's test now stands on a
  Times whose `/Differences` name a glyph the face lacks. pdf-font reads all ten bare faces back.
- **The archive gains it**: its keeping profile asks the same `fitted::outlines`, so a bare face it
  embedded unmodified under `substitute-stretch` is now written fitted; `--test archive` 896 of 896.
- **veraPDF 1.30.3 UA-1** on `PDFUA-Ref-2-10_Form` with its `/DR` font restated as Times-Roman (400),
  Courier (500) and Symbol (400) by name alone, `example.text.text` filled "Jane Doe" and, in Symbol,
  four Greek letters (`r2658/vera/`): each claim kept, one `/FontFile3 /Type1C` written, compliant,
  106 rules, none failed; `qpdf --check` clean; the field drawn condensed by poppler, as the window does.
- **The race (item 3)** is already fixed on the print stack's branch: round 2648's
  `tools/conformance/test-support/runnable.rs` (a stand-in created by `cp`, a child) and trap 335, in
  `round-2648` and `round-2654`, route `pipe.rs` and every other write-then-run test site through it.
  Main's census (`set_permissions` to an executable mode, `chmod`, and `fs::copy` beside a spawn) finds
  ten sites, all among that branch's; no copy-then-run site outside it. Nothing written here, so that
  branch merges clean.

**Left, in order.** (1) Record 2618's left 2 and 3 (the scratch-directory sweep's remainder, in
other lanes' crates but `pdf-signature`'s on-disk test; record 2598's left). (2) A font drawn from a
machine's face at widths not its own.

**Gates.** Over pdf-font, pdf-model and pdf-transform: fmt 0, clippy `-D warnings --all-targets` 0;
the Windows lint of those three libraries 0 (`platform-check --lint` 101 on main's `viewer-confined`
`relay.rs:95`, another lane's); the bins 0; nextest `--lib --bins --tests -j 8` under `xvfb-run -a`
with quorra-draw, pdf-archive and viewer-core 6 805 of 6 805, the manifest expecting none; rustdoc
private 0 for pdf-font and pdf-model; no fuzz check (no public type changed); conformance 0 after
`git add -N`, its record and repair-census findings fixed and re-run.
