# 2687 — A stroke is fitted under /SA and a hairline dashed on the page's grid

2026-12-10, worktree `pdf-viewer-lane3`, branch `round-2687` on main `f9cb40cf0`. Record 2670's
left 1 to 3, and its owed A/B. ADR 5701.

- **The 28 pixels (ADR 5701).** All inside `poppler-57-0`'s middle strip at 0.25, one level each,
  none on a cut. Two windows (rows 198 and 100 to 290) kept one; the black list cut to nothing
  still differed, and the main list bisected to command 1 071, two groups of 1 507 hatching
  strokes under `/SA`; without groups, clips or either half of them, one 0.24-unit stroke differed
  alone. `grid_fit` was asked under the surface's matrix, whose translation holds the corner: the
  fitted path moved by an `ulp` with the surface's top, and the mark took `thin_segment`'s closed
  form on some surfaces and not others. Fix: the fit is asked under the page's own matrix.
  **Failed first**: `stroke_adjustment_on_a_surface.rs`, 471 windows and 321 of 599 divisions.
- **Dashed hairlines (ADR 5701).** Cut into dashes in the path's space at the library's own
  resolution scale, then drawn by `hairline_edge` as the undashed ones. **Failed first**: the dashed
  pair in `first_row_of_a_surface.rs`, 107 windows and 18 of 18 divisions.
- **Witnesses** (record 2670's probe and after-figures): `poppler-57-0` at 0.25 strips 28 → 0 and
  29 → 0, a one-row window 0 → 0, a large one 22 → 4 (interior, another cause); `bug1721218_reduced`,
  `inks`, `zip-19` 0 → 0; `evince-1013-0` 7 203 and 9 762 unchanged.
- **`evince-1013-0`** (136 005 wide): 6 806 of 7 203 pixels are 0 against 255, from six rows above
  to 30 below each cut. Past 8 191 pixels a mark is drawn aliased, and `tiny-skia`'s edge clipper
  chops one crossing a strip's first row, so its fixed-point walk starts at the chop, not the mark's
  own top. The page's grid needs each row's crossing a function of the page's vertices: a scratch
  surface from the mark's first row (the hairline's construction), or an aliased converter.
- **The A/B.** `turn_path`'s binary from main, this branch and record 2670's parent is
  byte-identical (sha256 `5bc72808…`): its out-of-band rows at load 30–54 were the machine's. ABBA,
  four rounds, load 84 falling to 32, main | branch median (range): `shared-resources` p2 `seventh`
  10.1 (8.6–16.1) | 9.5 (7.1–10.7) ms, `step` 6.5 (5.3–8.3) | 5.0 (4.4–6.3) ms;
  `22060_A1_01_Plans` p1 `step` 27.6 (19.0–48.7) | 26.0 (17.3–39.8) ms.
- **Trap**: a strip difference away from every cut is not an edge; ask which construction drew the
  mark on each surface before reading its geometry.

**Gates.** One run on the final source (stamps equal): fmt 0; clippy `-D warnings --all-targets`
of render-cpu 0; `platform-check --lint x86_64-pc-windows-gnu` 0; `pdf-sandbox --bins` 0; nextest
`--lib --bins --tests` of render-cpu under `xvfb-run -a` 310 of 310, audit difference 0 against 0;
rustdoc 0; conformance exit 100 on this record's own three lines (length, gates, a path outside
the tree), fixed, then `records` and `evidence` 0. `fuzz` not owed: no public type changed.

**Ledger**: §10.7.4 `departed` before and after (the dashed pair added); §10.7.5 `implemented`
before and after (two `/SA` tests). **Left**: `poppler-57-0`'s 4 window pixels; `evince-1013-0`.
