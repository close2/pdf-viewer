# 2628 — A mark costs the pixels it reaches, not its bounding box

2026-12-08, worktree `pdf-viewer-lane3`, branch `round-2628` on main. The batch's robustness round
(`CLAUDE.md`'s second denominator): the pages round 2621 left drawing for minutes, profiled. ADR 5229.

- **Profiled** (`perf record`, release `render_at`, CPU, page one): `poppler-23773-1`, `evince-1013-0`
  and `GHOSTSCRIPT-695040-0.zip-99` in the area converter's row walks, `scan::mask_fill` and the
  masked `fill_rect`; `poppler-490-0` 79% in `area::union::Union::settle_as`.
- **Cause, ours (ADR 5229)**: a mark measured as area (ADR 1082) was cleared, summed, checked and
  drawn over its **bounding box**, so a thin diagonal cost the square of its length. The
  accumulator now keeps a window per row and its cells zero between marks; `scan::intersected`
  draws over 16-row bands held to the path's own columns (`scan::banded`, from the control
  points' hull). Byte-identical PNGs on the three pages that finish. **Failed first** (old
  behaviour planted): `a_thin_diagonal_costs_its_touched_cells_and_not_its_box` (998 998 cells for
  1000 rows), `a_thin_diagonal_is_drawn_over_bands_and_not_its_box` (the whole box drawn).
- **Times**, before → after, load 25–40: `poppler-23773-1` 0.25 83.6 s → 7.8 s; `evince-1013-0` 1:1
  24.1 → 16.8 s; witness 0.1 57.1 → 52.0 s; `zip-19` 1:1 0.58 → 0.66 s; `poppler-490-0` > 150 s both.
- **Not settled**: the witness's work is real (159 × 123 pixels at 0.05 and ~20 s: 25 610 strokes
  each covering the sheet) — a spent budget with a census, not built. `poppler-490-0` is 262+
  union marks of 10–17 k contours, 0.2–2.2 s each in starting rays `UNION_WORK` does not count; a
  per-mark count was built, bounded nothing, and was taken out.

**Gates.** fmt 0 and clippy `-D warnings --all-targets` 0 over render-cpu (the first run's clippy
101 was three lints in the new tests, fixed); `pdf-sandbox --bins` 0; nextest `--lib --bins --tests
-j 8` under `xvfb-run -a` of render-cpu and nine reverse dependents 6841 of 6841, render-cpu again
after the lint fix 290 of 290, audit difference 0 against 0; rustdoc 0; `turn_path` 3, not judged
(load 38 to 55 against 32, 0 of 36 outside); `launch_path` 101, one figure of 49 outside —
`bug1815476`'s live heap 21.8 MiB under its 33.3 floor, a row whose instructions ADR 4910 moved for
`DCTDecode` in the worker while its heap band stayed, so not re-banded here; conformance 0.

**Surveys.** Before (main's `safedocs`, the witness and `poppler-490-0` aside): `batch2/GHOSTSCRIPT`
5441 in 1004 s, 18 slow; `TIKA` 154, 0 slow; `batch3/MOZILLA` 6835 in 523 s, 6 slow; `batch6`
cairo 29 and evince 241, 0 slow; `openpreserve` 24 + 89 + 54, 0 slow. After: not finished in this round; round 2634 runs it.

**Ledger** §10.7.4 `departed` before and after, no row edit. **Left**, in order:
1. `poppler-490-0`: seed every union contour in one sweep rather than a ray each (ADR 5229), or a
   draw-level union budget independent of the strip plan.
2. The witness: a spent budget on composited pixels, checked inside the draw, sized from a census
   of the heaviest first pages timed on both sides.
3. `PDFBOX`'s residue head (round 2621's record, item 3) by the clause.
