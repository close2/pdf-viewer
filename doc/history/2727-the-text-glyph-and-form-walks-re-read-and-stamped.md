# 2727 — The text, glyph and form walks re-read and stamped

2026-12-10, `pdf-viewer-lane7`, branch `round-2727` (`cb06817d7`, `main` after round 2724). ADR 6021.

- **G5-text.** `how-text-is-selected-and-copied.md` was re-read stage by stage against today's code
  and stamped. **Running example**: §14.9.4's EXAMPLE is not the clause's last paragraph (W36).
  **1**: a program font's string is split through `font.rs::decode`, and a Type 3 font's by it; a
  metrics-only font's codes and a Type 3 glyph's own codes read back nothing (W33); the redaction
  test is `pdf-transform`'s; the word-gap threshold is `word_gaps.rs`'s. **2**: `Interpreted` keeps
  a provisional `Readback`, settled once the structure is asked (W21); `Described` is
  `accessibility.rs`'s. **3**: `joins` compares the left edges' heights (W32); GTK's confined window
  drags. **4**: `MAX_CHILDREN` and a truncated walk's missing range (W34); pages joined by a line
  break, one page without a range leaving the selection with none (W35). **5**: the window keeps
  the copied string; GTK's confined window copies.
- **G6-glyph.** `how-a-glyph-reaches-the-screen.md`, stamped. The commit stamp of its header is gone
  (W45), and `/Length` is 78. **1**: `CodeMapping`'s four variants (W41); one case where an installed
  face replaces the compiled-in one (W12); `drawn_glyph` is `drawing.rs`'s, ahead of the cache
  (W44). **2**: point contours are dropped before the substitute is wound (W37); no stretch below
  half (W38). **3**: the cache is bounded in bytes (ADR 4487) and holds borrowed faces (W39); a
  defect-refused glyph draws `.notdef`; `report_glyph_coverage` writes a sentence per kind of loss
  (W40). **4**: the converter is `pdf-archive-convert`, stated through ADR 2146. **5**: a tiling
  pattern's fill and stroke go to `tile` (W42), and §9.3.6's line-width sentence replaces ADR 0735
  as the reason; a hidden layer keeps the clip (W43).
- **G7-form.** `how-a-form-field-is-filled.md`, stamped. **1**: the field table is kept once per
  document (ADR 4458), which is its note's own redraw trigger. **2**: a script's question takes keys
  before the field (W47); Escape's `CancelField` (W15); the confined window's Tab. **3**:
  `CommitField { field, by }` reaches `form_selection` (W46); Escape is a third command. **4**: the
  `ask` and `warn` levels (W49). **5**: the kept-font bound and the splice's other roads (W48,
  W51). **6**: the save's verdict at every level (W14); the view state's edited values, not the log
  (W13); one writer saves beside the original in every window (ADR 4031).
- **Notes.** Every note names the files its sentences rest on, by full path. **ADR 6021**: a sentence
  about the PDF/A crates rests on the ADR that decided it, so no lane-4 file is in a glyph note.
  `UNSTAMPED` now holds two walks (G4-pdfa, G8-signature). Every *Run it* was run and holds. W50
  (the worker's loss and rebuild) is not taught; it stays open. No ledger row moved.

**Gates.** One `final.sh` over `conformance`, run twice: the first stopped at `bins` on the shared
disk quota (`os error 122`), and the second, on the same source (stamps equal), passed: fmt 0, clippy
0, bins 0, nextest 0 (531/531), doc 0, conf 0 (531/531); audit difference 0 against 0. *Run it*
exits 0 for every walk (readback, 1/1, 9/9, `400x1520`, 7/7).
