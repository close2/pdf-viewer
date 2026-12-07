# 4823 — Part 2's vertical metrics compare the displacement a program states

Session 2577. Status: **accepted**. ISO 14289-2 section 8.4.5.6; ISO 32000-2 §9.7.4.3, §9.9.1;
ISO 19005-4 section 6.2.10.5; ADR 4687.

## Context

Section 8.4.5.6's second paragraph: "If a composite (Type 0) font is used for rendering in vertical
writing mode … and if the associated embedded font program contains information about vertical
metrics of the glyphs, this information shall be consistent with the values of the DW2 and W2 keys
in the font descriptor dictionary." The check read only the first paragraph's widths.

## Decision

`pdfua::content` asks, under part 2, of each rendered code of a font `LoadedFont::is_vertical`
answers for, whether `program_vertical_advance` (the program's `vmtx` advance height, as a
downward displacement in ems) and `vertical_metrics`' `w1` (from `/DW2` and `/W2`) differ by more
than `shown::consistent` allows — the 1/1000 text-space unit the clause defines. The breach is
`FontRule::VerticalMetrics(code)`, printed as 8.4.5.6, first code once per font.

- `/DW2` and `/W2` are §9.7.4.3's entries of the `CIDFont` dictionary; the clause's "font descriptor
  dictionary" can mean nothing else, since no font descriptor holds them.
- Only the displacement is compared. `vmtx` states it outright; the position vector `v` is not a
  statement of the program (its vertical origin derives from `VORG`, or a bearing plus a glyph's
  bounds), which is the reading `pdf-archive` makes of ISO 19005-4 section 6.2.10.5's same sentence.
- A program without `vmtx` states nothing and disagrees with nothing.
- Part 1 section 7.21.5 states widths only, so the rule is part 2's.

## Consequences

`pdf-model/tests/pdf_ua_vertical_metrics.rs` builds Liberation Sans with `vhea`/`vmtx` and shows it
through `Identity-V` and `Identity-H`. None of the 37 moves: the veraPDF corpus's one 8.4.5.6 test
is a width test, which both readers already decide alike.
