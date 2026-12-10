# 2670 — A hairline at a surface's first row is the page's, and a group's buffer is reused

2026-12-09, worktree `pdf-viewer-lane3`, branch `round-2670` on main `8e683ef13`. Record 2657's left
2 and 3. ADRs 5565, 5566.

- **The first row (ADR 5565).** Record 2657's bisection stopped at a white polygon fill; the fill is
  not the cause. `poppler-57-0` composites in a four-component space, and with the main list cut to
  that fill the black list bisected to command 64 273: a 0.207-unit stroke under `/SA`, round cap,
  unequal scales — ADR 3333's library hairline. `tiny-skia` 0.12's hairline blitters clamp a pixel
  pair into the surface (`fy.max(0)`, `lower_y.max(1) - 1`) and its clipper chops at the surface's
  edge: the page drew 170/174 in rows 319/320, a one-row window of 320 nothing. Fix: a hairline whose
  reach crosses the surface's edge is drawn on a scratch surface at the reach's own page corner, and
  elsewhere off the page handed the page's vertices less the corner (`scan::hairline_edge`).
  **Failed first**: `first_row_of_a_surface.rs`, 108 windows and 18 of 18 strip divisions differing.
- **Witnesses**, whole against strips at 3 and 7 even cuts and three windows (a temporary `pdf-model`
  example over the first page, removed), main → this tree: `poppler-57-0` at 0.25 601 → 28 and 805 → 29, one-row
  window 201 → 0, window 82 → 22; `bug1721218_reduced`, `inks`, `zip-19` at 0.25 0 → 0;
  `evince-1013-0` at 1:1 (136 005 wide) 7 203 and 9 762 both sides — another cause.
  `render_at`'s own strips: `poppler-57-0` PNGs move at 1:1 and 0.25 (the cuts' hairlines); the
  other four are byte-identical to main.
- **The memset (ADR 5566).** A finished group's buffer is the next group's (two kept), and only its
  window — its band where it has none — is cleared or copied from the page. **Failed first**: 106
  buffers for 106 groups with none kept. `poppler-57-0` at 1:1, main → this tree without 5565's call:
  CPU time 241.98 → 213.16 s (−11.9%), user instructions 701.64 → 700.40 G; wall at load 32-69 within
  noise (base 102.6/101.2, after 115.4/94.2 s). PNGs byte-identical on all five witnesses.
- **Trap**: a bisection over a list with `DisplayList::black` cuts one of two lists, and the defect
  was in the one not cut: ask `black()` before reading a bisected command as the cause.

**Gates.** One run on the final source (stamps equal): fmt 0; clippy `-D warnings --all-targets`
of render-cpu 0; `platform-check --lint x86_64-pc-windows-gnu` 0; `pdf-sandbox --bins` 0; nextest
`--lib --bins --tests` of render-cpu under `xvfb-run -a` 306 of 306, audit difference 0 against 0;
rustdoc 0; conformance exit 100 on this record's own two lines (a path outside the tree, no gate
statuses), fixed, then `records` and `evidence` 0. `turn_path` exit 101 at load 30.6 → 54.2, 27 of 36
judged, 3 outside (`shared-resources` p2 `seventh` 1.61, `step` 15.25; `22060_A1_01_Plans` p1 `step`
57.96), not A/B'd here; `launch_path` exit 0, its clocks not judged (load). `fuzz` not owed: no public type changed.

**Ledger**: §10.7.4 `departed` before and after (two tests and `hairline_edge.rs` added); §11.4.4
and §11.4.5 `implemented` before and after (the reuse test added). **Left**, in order: the 28 pixels
`poppler-57-0` still differs by across strips (bisect the black list first);
`evince-1013-0`'s strips past the library's range; a dashed hairline at a surface's edge (declined).
