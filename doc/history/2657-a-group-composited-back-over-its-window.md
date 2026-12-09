# 2657 — A group composited back over its window, and a draw refused before it draws

2026-12-09, worktree `pdf-viewer-lane3`, branch `round-2657` on main (`d665de280`). The batch's
robustness round: ADR 5365's left half and ADR 5405's named next step. ADRs 5461, 5462.

- **Groups (ADR 5461).** Profiled first (`perf`, release `render_at`, `poppler-57-0` at 1:1, 132 s):
  `blend::composite` 16.5%, `memset` 12.4%, `gather` 10.5%, `source_over` 5.0% — the brief's premise
  held. Each group now composites back only its window: its elements' extent (`surface::marks_extent`,
  shared with the soft masks' rows) within its band and clip's columns, cut, composited by the same
  per-pixel function and put back; an empty window is not drawn; the group is charged its window.
  **Failed first**: `a_groups_buffer_is_held_to_the_pixels_it_can_change`, 87 859 348 pixels (146
  sheets) for 140 one-square groups. Byte-equality over seven constructions on a page, a strip and a
  window: `a_group_drawn_on_its_window_is_the_group_drawn_across_the_surface`.
- **Times**, base → fix, PNGs byte-identical: `poppler-57-0` 1:1 129.8 → 72.7 s (152.8 → 82.0 s under
  load 82), 0.25 44.8 → 45.2 s; `bug1721218_reduced`, `inks`, `evince-1013-0`, `zip-19` at 0.25 too.
- **A construction rejected**: drawing the group on a `Surface::showing` window with its own mask
  cache (ADR 2132) took the same time but moved two pixels of `poppler-57-0` by a level. Bisected
  (`split_off_commands`): main's own one-row window of that page differs from the page drawn whole in
  175 pixels, first from a white polygon fill — an edge cut at a surface's first row. Owed, not taken.
- **The demand (ADR 5462)**: `composited::least_spend`, a lower bound of the spend — each mark's whole
  pixels inside its reach and its clip's wholly admitted rectangle — refused as
  `CpuRasterError::CompositedDemand` before the pixmap; `may_pass` skips the walk where leaves × area
  is within the limit; `least_composited` reads it; `safedocs survey` says it. The witness at 1:1:
  198.7 G demanded, the whole run **327 ms** where the spend took ~50 min. Census (36 pages and
  `poppler-57-0`): no demand above its 1:1 spend (`GHOSTSCRIPT-695533-0` 156.48 M of 156.97 M;
  `GHOSTSCRIPT-688696-0`, the heaviest that finishes, 0.47 M). Tests each side: the witness's shape
  refused having spent 0, the bound never above the spend (one strip and four), and `pdf-model`'s
  `composited_demand` (the witness refused; `GHOSTSCRIPT-688696-0` not).
- **Found**: `zip-19` at 1:1 drew in 0.49 s before ADR 5405, refused since (68.7 G spent; demand 385 G).

**Gates.** fmt 0, clippy `-D warnings --all-targets` 0 over render-cpu, pdf-model, safedocs; `pdf-sandbox
--bins` 0; nextest `--lib --bins --tests -j 8` under `xvfb-run -a` of those and 28 reverse dependents 8903
of 8903, audit difference 0 against 0; after the last edits render-cpu and safedocs 310 of 310,
`composited_demand` 2 of 2; rustdoc 0; `fuzz` 0; conformance 0. Not run: `launch_path` (trap 10's
release worker, then stopped at the wall) and `turn_path` (stopped; its rows unjudged, load 35-38 of 32).

**Ledger**: §11.4.4 and §11.4.5 `implemented` before and after (the byte-equality test added to
each); §C.1 is informative. **Left**, in order: the spend's measure on `zip-19` (a page that finishes,
refused); a surface's first row measured as the page's for a mark cut there (strips and windows of
`poppler-57-0`); the group buffer's `memset` (a buffer reused and cleared over its window).
