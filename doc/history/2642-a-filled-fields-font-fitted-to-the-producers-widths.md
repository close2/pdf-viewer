# 2642 — A filled field's font fitted to the producer's widths keeps the PDF/UA claim

2026-12-09, `pdf-viewer-lane3` on main 0049b28ab, over round 2634's branch.

- **The answer (A2116, option 3)**: a filled field's unembedded simple `/DA` font whose widths
  are not the shipped face's, drawn from Liberation Sans, is given a copy of the face with the
  window's fitting written into its outlines and each shown glyph's advance restated to the width
  it is laid out at, its identity records renamed because the OFL reserves "Liberation" for the
  unmodified program (ADR 5341). The claim is kept; ISO 14289-1 section 7.21.5's consistency is
  read back through `LoadedFont`'s own program advances.
- **The move**: `pdf_font::fitted` is the one construction — the writer chosen by outline
  format, the rename, scale-restate-rename-measure, and the outline proof with its rounding —
  taken out of `pdf-transform`'s `described.rs` and `fonts.rs`, which keep their decisions and
  call it. Three conversions' SHA-256 were pinned from the tree before the move and pass after it.
- **What stays the named removal**: a font drawn from a machine's face, from a bare CFF face
  (Times, Courier, the symbol faces) at widths not its own, and two shown codes on one glyph at
  two widths. ADR 4989's test now stands on a Times at widths of 500.
- **veraPDF 1.30.3 UA-1** on `PDFUA-Ref-2-10_Form` with its `/DR` font restated as a described
  TrueType Arial at widths all 500, `example.text.text` filled "Jane Doe" (`r2642/vera/`):
  compliant, 106 rules, none failed; `qpdf --check` clean.

**Trap.** A copy restated at stretch one draws the same points wound the other way: compare
outlines through `fitted::draws_as_written`, not by commands.

**Left, in order.** (1) A fitted copy of a bare CFF face (the Foxit faces reserve no name;
`fitted::outlines` writes no bare program). (2) Record 2618's left 2 and 3.

**Gates.** Over pdf-font, pdf-model and pdf-transform: fmt 0, clippy `-D warnings --all-targets`
0, the Windows lint 0; the bins 0; nextest `--lib --bins --tests -j 8` under `xvfb-run -a` with
quorra-draw, pdf-archive and viewer-core 6 803 of 6 803, the manifest expecting none; rustdoc
private 0; fuzz check 0 (`ShippedProgram::program` became a `Cow`); conformance 0 after
`git add -N`, its two quotation and record findings fixed and re-run.
