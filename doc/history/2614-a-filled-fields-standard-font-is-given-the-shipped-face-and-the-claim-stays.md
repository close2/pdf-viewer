# 2614 — A filled field's standard font is given the shipped face, and the claim stays

2026-12-08, `pdf-viewer-lane6` on round 2610 (unmerged).

- **The construction moves to `pdf-font` (ADR 5117)**: `pdf_font::shipped_program` holds what A47's
  conversion read off the shipped face — `Measured`, `postscript_name`, `restated_encoding`,
  `truetype_encoding`, `state_widths` — unchanged, and a composite `for_a_standard_font` for one of
  the fourteen named alone, refusing by name another face drawn, an unreached shown code, or a face
  advance more than a thousandth of an em from the laid-out width. `pdf-transform`'s
  `archive::fonts::described` calls it; its proof, losses and shared program stream stay there.
  No dependency is added: `kurbo`'s exact extents would have linked four unaccounted `unsafe`
  packages into the document process (`unsafe_dependencies` failed), so a pen follows each
  segment's height and its derivative's roots; all fourteen faces measure to the same `f32`.
- **The fill (ADR 5118, A2096 option 2)**: where the document claims PDF/UA, each field appearance
  the save writes names, for a shown standard font with no descriptor, a new font object beside the
  producer's: its dictionary, the descriptor, the widths, the encoding restated for `TrueType`, and
  the face's program once per save. The producer's font is untouched; a refused font still removes
  the claim by name (ADR 4989). Tests: pdf-model
  `a_typed_value_in_a_standard_da_font_embeds_the_shipped_face_and_keeps_the_claim` (failed while
  the claim check could not see the written font), ADR 4989's test now on `/Arial`, and pdf-font's
  two `shipped_program` tests.
- **veraPDF 1.30.3** on `PDFUA-Ref-2-10_Form` with `example.text.text` filled
  (`r2614/Form-field.pdf`): auto-detected UA-1 and passes, 106 rules, 1 083 checks, none failed.
- **The archive** over 154 veraPDF-corpus files naming a standard font and the 9 PDF/UA reference
  files, `--to 2b` and `--to 4`, the base built against this tree: 321 of 326 outputs
  byte-identical; 5 differ only in the XMP history's `stEvt:when` and the `/ID` after it, which
  differ between two runs of the base too, with the same reports and veraPDF verdicts.

**Trap.** `pdf-transform --test verbs`'s `scratch()` names `pdf-transform-test-<pid>-0` under
nextest, whose every test is a process; a recycled pid finds a dead run's files (4 354 such
directories in `/tmp`), and `a_single_valued_flag_given_twice_is_a_usage_error` failed once on them.

**Left, in order.** (1) A `/DA` font described without a program, or not standard, still removes
the claim. (2) The verbs test's scratch directory. (3) Record 2598's left 2 and 3.

**Gates.** fmt 0 and clippy `-D warnings --all-targets` 0 over pdf-font, pdf-model and
pdf-transform; `platform-check --lint x86_64-pc-windows-gnu` 0; the bins 0; nextest `--lib --bins
--tests -j 8` under `xvfb-run -a` of those and pdf-archive, viewer-core: 6 776 of 6 777, the verbs
flake above passing 32 of 32 alone, the manifest expecting none; rustdoc private 0; conformance 0
after `git add -N`. No public signature changed, so no fuzz check.
