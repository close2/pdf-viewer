# 2663 — A mark refused for its matrix is charged nothing, and zip-19 draws again

2026-12-09, worktree `pdf-viewer-lane3`, branch `round-2663` on `round-2657` (`79e649eee`, on main
`e8e63f7b4`). Record 2657's left 1: `GHOSTSCRIPT-695040-0.zip-19.pdf` refused at 1:1. ADR 5509.

- **Cause.** Read off the list (52 628 commands, 3168 × 2448): 49 696 marks whose matrices are not
  finite (`a: NaN, c: inf, e: inf`), 385.41 G of its 385.43 G demand, a sheet each. §8.3.4 NOTE 3's
  refusal (`pdf_render::paint_space`) draws each as nothing in `draw_fill`, `draw_stroke` and the
  image draw; the charge and the demand read their `NaN` reach through `f64::max`/`min`, which keep
  the other operand, and so measured the whole band and sheet.
- **Fix.** `encode::refuses_mark`, the same refusal stated for the measure: `encode_command` returns
  before the clip, the charge or a computed blend's layer; `Least::mark` counts it zero.
- **Failed first**: `a_mark_refused_for_its_matrix_is_charged_nothing`, demand 20 000 064 for one 8 × 8
  square beside 2 000 refused marks; now demand 64, spend 100, pixels the square's alone. And
  `composited_demand::a_page_of_marks_refused_for_their_matrix_is_drawn` on the page.
- **Times**, release `render_at`, base (2657 with the limit raised to draw) / this, load 120–145:
  `zip-19` 1:1 0.55–0.77 / 0.58–0.59 s, drawn (demand 19.67 M); 0.25 0.39–0.49 / 0.39–0.45 s;
  `GHOSTSCRIPT-695533-0` 1.75 / 1.53 s; `GHOSTSCRIPT-688696-0` 3.39 / 2.53 s. PNGs byte-identical on
  all four. The witness at 1:1: refused by the demand in 0.34 s.
- **Census again** (ADR 5405's 34 pages at 1:1, the witness at 0.1 and 0.2): nothing refused; the
  heaviest that finishes is `zip-37`, 22.15 G, so `COMPOSITED_LIMIT`'s comment and `composited_demand`'s
  heaviest page now name it (factor 3.1); `GHOSTSCRIPT-688696-0` spends 13.12 G (was 33.00 G before
  ADR 5461); the witness 1.99 G and 7.96 G, unchanged — none of its marks is refused.

**Gates.** fmt 0, clippy `-D warnings --all-targets` 0 over render-cpu and pdf-model (again 0 on the
final source); `pdf-sandbox --bins` 0; nextest `--lib --bins --tests -j 8` under `xvfb-run -a` of those
and 29 reverse dependents 8851 of 8916, the 65 others `pdf-media-worker` and `pdf-script-worker` not
built beside them (trap 10); built, the 65 pass 65 of 65; audit difference 0 against 0. After the
last edits render-cpu `--lib` 100 of 100, `composited_demand` 3 of 3 (`zip-19` demand 19.67 M, spent
20.41 M; `zip-37` demand 22.14 G); rustdoc 0; conformance 0 after this record; `fuzz` not owed (no
public type changed). The walks, with 2657's, on the branch rebased onto main `5a6a697ba` (round
2667): `turn_path` 36 of 36 judged, 0 outside; `launch_path` 83 banded, 0 not judged, 0 outside
(bring-up 55.3 ms). Four turn rows and one launch row first read outside at load 22-37 were load:
an alternated A/B against main put the two arms together (record 2667).

**Ledger**: §8.3.4 `implemented` before and after (`encode.rs` and the test added); §C.1 is
informative. **Left**, in order: record 2657's left 2 (a surface's first row and column cut as the
page's) and 3 (the group buffer's `memset`), not reached; a finite matrix whose reach overflows is
still charged its band (no page states one); ADR 5229's box as the charge for a finite mark.
