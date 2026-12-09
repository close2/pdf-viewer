# 2634 — A union's starting windings are read in one sweep

2026-12-09, worktree `pdf-viewer-lane3`, branch `round-2634` on round 2628's `564ea3fe8`, rebased onto `main` `c6a08a80a`. The batch's
robustness round: 2628's after-survey, the launch gate's heap floor, `poppler-490-0`. ADR 5277.

- **`poppler-490-0` (ADR 5277)**: every contour a walk could not enter started from a ray of its own
  across the grid, quadratic in contours that cross nothing. Which contours need one depends on the
  crossings alone, so they are found first and every winding is read in one sweep from the left (a
  Fenwick tree of spanning edges' right ends, the exact predicates only where a box holds the point
  or an end lies on its row). **Failed first**: `a_row_of_squares_reads_its_starting_windings_in_one_sweep`
  counted 1 002 000 edges for 4000 with the old rays planted. `the_sweep_reads_the_winding_a_ray_from_either_side_reads`
  holds the sweep to a brute-force ray from either side on 24 tie-heavy marks.
- **Times**, 2628's binary → this one, PNGs byte-identical on all six: `poppler-490-0` 0.25 823.0 →
  188.9 s (side by side, load 42–55); `poppler-23773-1` 7.0 → 6.2 s; `evince-1013-0` 24.0 → 22.8 s;
  witness 0.1 71.5 → 87.1 s; `zip-19` 0.69 → 0.79 s; `inks.pdf` 69 → 75 ms (load 45–78, three rounds beside).
- **The witness** (`GHOSTSCRIPT-695040-0.zip-99`): 2.1 s at 0.01 (32 × 25), 22.9 s at 0.05, ~80 s at 0.1 — area.

**Heap floor.** `bug1815476`'s first-page live heap, five gate children each: `f03306067^` and
`f03306067` (ADR 4910) and main `0496fe3ab` all read 37.08 MiB, and this round's tree on `c6a08a80a`
(round 2628 merged) reads 37.072 to 37.086 MiB as the medians of five groups of five, 36.902 to 37.099
in all 25, inside 33.33 .. 40.77. 2628's 21.8 did not reproduce on any commit read; the band stands
and no question is filed.

**Surveys** (2628's `safedocs` `564ea3fe8` after, 2628's main before; load 22 to 132 beside three
lanes). `batch2/GHOSTSCRIPT` 5441 in 1004.0 → 924.5 s, 18 → 17 slow, 416 incomplete both; `TIKA` 154,
4.8 → 4.3 s, 0 slow; `batch3/MOZILLA` 6835 in 522.8 → 560.4 s, 6 → 3 slow, 107 incomplete both;
`batch6` cairo 29 (2.5 → 4.6 s) and evince 241 (16.7 → 14.3 s), 0 slow, incomplete 2 and 15 both;
`openpreserve` 24 + 89 + 54 (3.4 → 1.6, 0.3 → 0.2, 12.0 → 3.8 s), 0 slow, incomplete 2, 21 and 6
both. No unavailable-decoder note anywhere. **Owed**: `batch6/poppler-gitlab` (`pg-nohang`), after
stopped at 40 min on `poppler-57-0`, before on main not run.

**Gates.** On `564ea3fe8`: fmt 1 (then formatted), clippy `-D warnings --all-targets` 0 over render-cpu;
`pdf-sandbox --bins` 0; nextest `--lib --bins --tests -j 8` under `xvfb-run -a` of render-cpu and nine
reverse dependents 6843 of 6843, audit difference 0 against 0; rustdoc 0. On `c6a08a80a`: fmt 0, clippy 0;
`launch_path` 0, 49 figures banded, 0 outside; `turn_path` 3, 0 of 36 judged (built under a profile of
its own, load 17 to 132), 0 outside; conformance 0.

**Ledger** §8.5.3.3.2 `implemented`, §10.7.4 `departed`, before and after. **Left**, in order: the
witness's spent budget on composited pixels, its constant from a census of the heaviest first pages
timed on both sides; `batch6/poppler-gitlab` before and after; `PDFBOX`'s residue head (2621, item 3).
