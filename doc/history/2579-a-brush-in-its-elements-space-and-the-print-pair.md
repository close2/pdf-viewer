# 2579 — A brush stated in its element's space, one run a pattern line, and the print pair

2026-12-07, `pdf-viewer-lane6` on main at `a1a64c4d1`. Record 2566 left joining a pattern line's
runs under a derived tolerance and a tiling-pattern glyph as a `VisualBrush`; review 2575 left
review 2572's three sums and `/PrintClip`.

- **A defect on paper (ADR 4840).** `pdf_render::Shading::transform` places a shading in the list's
  space; the XPS writer composed it with the command's transform once more and its reader undid the
  same, so check 3 was exact while every gradient or mesh brush under a non-identity transform was
  misplaced — CI's `pattern-text.pdf` line started its ramp at x = 1 800 and printed transparent,
  and passed on extracted text and whole-page similarity. Now `markup::in_element_space` carries the
  list's shading into the element's space and the reader reads into the list's. mupdf (evidence)
  drew no pixel of the line before and the ramp from 72 to 330 after.
- **Joined runs (ADR 4838).** No tolerance: §8.7.2 fixes a pattern to the page, so every glyph's
  brush in the run's space is the same bytes; the fixture's 18 runs are one.
- **Tiling text (ADR 4837).** Declined: the list holds folded copies, not a cell; the clause reading
  and the provenance side table a builder needs are written down; the fallback stays `NotAGlyphFill`.
- **`/PrintClip` (ADR 4839).** A print job already states `/PrintArea` and `/PrintClip`
  (`render_for_printing`, ADR 1227); a test pins it, planted out it fails.
- **The sums (review 2579).** [M1.1] and [S1.1] bind ECMA-376 Part 2 (OPC): 74 producer rows,
  54 met, 18 not reached, 2 a consumer's, none broken. [M0.5] was broken by [M11.1]'s brushes until
  this round.
- **CI**: `printed_check` fails a `TEXT` page that inks under half the original's inked pixels;
  the loop's comment names it. Push `ci/round-2579-1` to see Windows hold it.
- **Tests**: `gradients.rs` brush placement, one-run line, moved pattern (each failed first);
  `viewer-core` `print_xps_content_box.rs` (three).
- **Ledger**: no row moves (ECMA-388 and OPC are not ledgered).

**Gates.** Over `print-job print-windows viewer-core`: fmt 0, clippy `-D warnings --all-targets` 0
(after lint fixes); `platform-check.sh --lint x86_64-pc-windows-gnu` 0; `pdf-sandbox`,
`pdf-media-worker`, `pdf-transform` `--bins` 0; nextest `-j 8 --lib --bins --tests` of those and
`viewer-ffi viewer-host viewer-confined` 1 785 of 1 785, then of the three after the lint fixes 938 of
938 (manifest: none); rustdoc private 0 for each; `fuzz` not owed (no public type changed);
conformance 0 after this paragraph.

**Left**, in order: Windows CI's reading of the ink check; the tiling side table (ADR 4837) in a round
owning `pdf-render` and `pdf-model`; `DisplayList::set_content_clip`'s comment naming the print pair.
