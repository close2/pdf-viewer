# 2556 — A table whose page goes leaves no cell behind

2026-12-06, worktree `pdf-viewer-lane4` on branch `round-2552` (round 2552's commit on main
`0625d10a5`). The brief's subject: replacing a page leaves no table span reaching past its rows.

- **The cause.** Rebased onto ADR 4602's structure pruning, the PDF/UA walk had `update ReplacePage`
  keep the claim on 7.2-t15-pass-a and 8.2.5.26-t01-pass-a, both `SpanPastTable`. Each is one page
  with one table whose first row holds an empty `TD` with `/RowSpan 2` (no `/K`, no `/Pg`). The walk
  took out every item drawn on the page and each element "left holding nothing"; the empty cell held
  nothing to take, so it, its row, its table and the `Document` stayed: a one-row table with a cell
  spanning two. `DeletePage` walks the same code; `InsertPages` takes nothing out.
- **The fix (ADR 4681).** An element the walk changed that is left holding no content goes, the
  empty elements under it with it; one the walk did not change keeps its emptiness. Where a page
  takes some of a table's rows and not all, the update asks the written file's grids
  (`pdfua::table_breaches`, ADR 4651's reading, now public) for both parts, and a breach the source
  did not have settles the claim as `Unshown::TableCut`: rewriting a `/RowSpan`, or adding a cell
  where a span left a hole, would state a table the producer did not.
- **Fixtures, failing first**: `a_table_whose_page_goes_leaves_no_cell_behind` (ReplacePage and
  DeletePage, parts 1 and 2; failed as `SpanPastTable` on a kept claim) and
  `a_table_cut_by_a_deleted_page_takes_the_claim` (parts 1 and 2; failed as `Kept`).
- **The walk** (`tools/state.sh --round 2556 writer`, exit 0): inputs 526, met by both 241. (c) is 0
  for every operation; `update ReplacePage` (a) 199 (b) 29 refused 13, from (a) 197 (c) 2.
- Ledger: no status moves (14.7.1, 14.7.5.4, 14.8.5.7 stay implemented).
- Left, in order: a table cut across pages kept whole by reading which rows a span reaches, if the
  owner wants the claim kept there; record 2552's left items.

**Gates.** fmt 0; clippy `-D warnings --all-targets` over pdf-transform and pdf-model 0;
`tools/platform-check.sh --lint x86_64-pc-windows-gnu` 0; check 0; nextest `--lib --bins --tests
-j 8` of pdf-model, pdf-transform, pdf-archive, viewer-core, pdf-vfs, viewer-host and viewer-ffi
under `xvfb-run -a`: 6905 passed, 32 failed, every one a media test run before `pdf-media-worker`
and `quorra-sound` were built (the bins step built only pdf-sandbox and pdf-transform); with them
built, the 35 tests of those binaries pass, so the difference from the manifest (empty) is none.
rustdoc 0; `fuzz` 0; `cargo test -p conformance --no-fail-fast` 0 after `git add -N`.
