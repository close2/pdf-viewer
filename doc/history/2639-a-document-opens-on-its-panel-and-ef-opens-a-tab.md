# 2639 — A document opens on its panel, `ef` opens a tab, and the device test's exit crash is not reproduced

2026-12-09, `pdf-viewer-lane5`, branch `round-2639` on main `b71167fb3` (round 2637 merged; round 2635
has not, so `runnable.rs` waits).

- **The `SIGSEGV` (ADR 5319)**: round 2633's two crashes of `page_one_s_marks_are_drawn_on_the_graphics_device`
  came after `ok`, in runs of 15 and 18 s, so both waited behind another user's device work, and neither
  left a core (`ulimit -c 0`). With cores on, 380 runs on main and on round 2633's `render-raster` diff —
  alone, through nextest, two at once beside twelve busy loops, behind a held lock — crashed none. No
  frame to name. The close still drops every lane and joins the device and its warm-up (ADR 5245), the
  lock is per process, and GTK draws on llvmpipe. No change and no mask: nextest fails a signal after
  `ok`, and the next one is to be caught with a core.
- **A collection at opening (ADR 5317)**: `viewer_host::panel::Tab::at_opening`. A `/PageMode` that names
  a panel comes first, as a choice. Otherwise a §12.3.5 collection whose `/View` is not `H` opens on
  the files panel. The confined window asks `Opening` and `Collection` in the exchange after page one is
  on screen (`AtOpening`), then shows the notebook and asks for the panels. If the reader pressed `o`
  first, that choice stands.
- **`ef` in a tab (ADR 5318)**: the extracted bytes are kept on this side (`ConfinedWindow::embedded`)
  and passed to a second worker as `FileBytes`. That covers the first open and a restart, and nothing
  is written to disk. The tab is named by `Named::embedded`, next to the holder. The open is decided by
  `may_open_extracted` at `--embedded-documents=`, and runs from an idle, in front.
- **Tests**: `a_document_opens_on_the_panel_it_asks_for`, `an_embedded_document_named_by_ef_opens_in_a_tab_of_its_own`,
  `an_embedded_document_refused_is_said_and_opens_nothing`, and the rule's unit test. The files test
  no longer presses `o`. Planted: the answer not acted on, and the idle that opens nothing, each fail.
- **Ledger**: §12.3.5.1 and §O.2.1 stay `implemented` and gain the tests. `doc/todo/15` loses its row 1.
- **Lead**: §12.3.5.1's row says `/View H` keeps "the sidebar closed until a person opens it". The
  in-process GTK window opens its notebook for every document, and its tab is not chosen by `at_opening`.

**Gates.** Over `-p viewer-host -p viewer-gtk`: fmt 0, clippy `-D warnings --all-targets` 0, rustdoc 0 each.
Bins 0, fuzz check 0. Nextest under `xvfb-run -a` of those two and their reverse dependents (`viewer-confined`,
`viewer-device`, `viewer-accessibility`, `viewer-ui`, `viewer-ffi`): 1334 of 1334 passed. `viewer-gtk --lib` 0 (102
passed). The device test on this build: 30 of 30 alone, 60 of 60 under load. Conformance 0 (511 passed), run
again after the first run failed on this paragraph's placeholder.

**Habit.** A crash that comes only under another user's load is caught by the run that saw it. Run
device tests with `ulimit -c unlimited` from a scratch directory, so the one crash in thirty leaves its core.
