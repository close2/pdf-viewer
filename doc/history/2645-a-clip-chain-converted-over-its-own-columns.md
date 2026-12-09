# 2645 — A clip chain is converted over its own columns

2026-12-09, worktree `pdf-viewer-lane3`, branch `round-2645` on `round-2642` (`5776398d2`). The batch's
robustness round: the page that hung round 2634's survey, the witness's budget, `batch6/poppler-gitlab`. ADR 5365.

- **`poppler-57-0` (ADR 5365)**: profiled at 1:1 (`perf`, release `render_at`), 69% `scan::mask_fill` and
  23% `memset` under `MaskCache::get → compose`. A probe counted 60 981 distinct chains built in two minutes,
  ~900 000 on the page: a 45° hatch whose every tiling cell carries its own Table 74 `/BBox` clip inside the
  painted polygon's, each chain converted across all 3371 columns of its band for a cell two pixels across.
  No bound counts that cost (`MAX_TILE_COPIES` bounds copies, each small). A chain is now converted over the
  page columns its bound admits — a window on the page's grid (ADR 2132) — and widened, zero outside.
  **Failed first**: `a_cells_clip_is_converted_over_its_own_columns_and_not_the_pages`, 6 592 000 pixels for
  3296 band rows (2000 a row). `a_chain_converted_over_its_own_columns_is_the_chain_converted_whole` holds
  page, strip and window masks byte-equal to the whole-width build.
- **Times**, base → fix, PNGs byte-identical where both finish: `poppler-57-0` 0.25 241.6 → 48.4 s; 1:1
  over 20 min → 190 s (load 33); `bug1721218_reduced` 0.51 → 0.40 s, `issue12810` 0.60 → 0.59 s,
  `evince-1013-0` 18.3 → 16.6 s; `issue16038`, `inks`, `zip-19` identical. What remains of `poppler-57-0`
  is its 978 groups, each a whole-strip buffer cleared and composited: composited area.
- **The witness's budget**: not built — a constant without its census would be tuned to one file. The
  measure: a command's marks' reach within the band its clip admits, summed over a draw's strips by one
  counter their caches share, refused by name; the census times the surveys' slow first pages at 1:1.

**Survey** `batch6/poppler-gitlab` (`pg-nohang`, 462): not finished. Before (`0496fe3ab`, main ahead of
round 2628) ran 40 min and was down to `poppler-57-0` alone when stopped; a rerun without it and the after
pass queued behind round 2646's clocked and launch walks past this round's wall, and were stopped unrun.

**Gates.** fmt 0 and clippy `-D warnings --all-targets` 0 over render-cpu; `pdf-sandbox --bins` 0;
nextest `--lib --bins --tests -j 8` under `xvfb-run -a` of render-cpu and nine reverse dependents 6849 of
6849, audit difference 0 against 0; rustdoc 0; conformance 101, its only two failures this record's draft
(no gates paragraph, a path outside the tree), both 0 when re-run on the finished record.

**Ledger** §8.5.4 `implemented` (one test added to its list), §8.7.3.1 `implemented`, §10.7.4 `departed`,
before and after. **Left**, in order: the `poppler-gitlab` survey before (less `poppler-57-0`) and after;
the witness's spent budget on composited area with its census; `poppler-57-0`'s group buffers held to their
own band and columns; `PDFBOX`'s residue head.
