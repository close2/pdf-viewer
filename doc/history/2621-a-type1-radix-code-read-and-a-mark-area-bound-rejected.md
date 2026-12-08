# 2621 — A Type 1 radix code read, and a bound on mark area rejected

2026-12-08, worktree `pdf-viewer-lane3` on round 2616's branch. The batch's robustness round
(`CLAUDE.md`'s second denominator) over the populations no round had walked; ADRs 5173 and 5174.
Two parts with a handover.

- **The survey, before** (`safedocs survey`, round 2613's commands, frozen pre-edit binary):
  `batch1/PDFBOX` 3792 documents in 263 s — 7 unopenable, 13 locked, 2 encrypted beyond us,
  7 pageless, 318 incomplete, 2 slow. The rest stopped at the hang below.
- **Cause 1, ours (ADR 5173)**: `no character code maps to a glyph` on Adobe programs of 1988
  (`Universal-NewswithCommPi`, `Carta`) whose built-in encoding writes `dup 8#40 /space put %032`.
  The PostScript Language Reference §3.2.2 admits `base#number` and makes `%` a comment to the
  line's end (§9.9.1 NOTE 2 sends the cleartext there); `type1::postscript_integer` reads the
  radix and the tokenizer skips comments. 7 of `PDFBOX`'s 9 such documents; `PDFBOX-2348-0`'s
  Carta symbols looked at beside `pdftoppm`. Not a repair: the programs conform. **Failed first**:
  `an_assignment_whose_code_is_a_radix_number_is_read`, `an_assignment_inside_a_comment_assigns_nothing`.
  Golden pages to move: none (radix census of `pdf.js` finds no document, calibrated).
- **The hang (ADR 5174, rejected)**: `GHOSTSCRIPT-695040-0.zip-99`'s first page does not finish —
  a damaged stream kept under ADR 0343 leaves `9413 w` in force and 25 621 strokes reach across
  the sheet. A demand bound on mark area, the group-blit bound's construction, was built and
  censused over 33 468 first pages. At the stroke's real reach it parts the witness (198.7 G)
  from `zip-19` (27.8 M), but time per demanded pixel spans ~45× across pages and scales: at a
  window's scale the witness demands less than `evince-1013-0`, which draws, admits. Taken out
  whole; the patch and census are in the round's scratch (`mark-bound.patch`).
- **Ledger** §9.6.5.2, §9.9.1 `implemented` before and after; no row edit.

**Gates.** fmt 0 and clippy `-D warnings --all-targets` 0 over pdf-font; `pdf-sandbox --bins` 0;
nextest `--lib --bins --tests -j 8` under `xvfb-run -a` of pdf-font, pdf-model, pdf-archive,
pdf-transform, pdf-vfs, pdf-sandbox, viewer-core: 7026 of 7026, audit difference 0 against 0;
rustdoc 0; conformance 0 at the second run (four `// not a repair:` notes, this paragraph).

**Left**, in order:
1. The witness's hang, profiled first (the stroke outline of a 9413-unit width, or ADR 1082's area
   pass); then a spent budget or the fix, in its own ADR. `poppler-23773-1` and `poppler-490-0`
   (over 120 s at a quarter scale, not area) are a separate unprofiled kind.
2. The surveys, before and after: `batch2/GHOSTSCRIPT` and `TIKA`, `batch3/MOZILLA`, `batch6`,
   `openpreserve`'s three, with the hang documents moved aside; `PDFBOX` after.
3. `PDFBOX`'s residue head: 26 XObjects outside `/XObject` (the file's, §7.8.3), 9
   `max_mesh_refinement`, 7 shading colour spaces, 16 Flate damage.
