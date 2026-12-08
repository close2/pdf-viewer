# 2608 — The confined window asks a viewer behind a pipe, and a clock says what it claims

2026-12-08, `pdf-viewer-lane5` on rounds 2598 to 2605 and 2602 (unmerged).

- **The seam (ADR 5069)**: `viewer_host::answering::Answering` has `Viewer::query`'s signature; the
  in-process `Viewer` implements it by calling itself, and `ConfinedWindow` over `Heard`, the
  answers its courier asks (selection, find of the bar's needle, highlight, focus) in the same
  exchange as the frame. Decisions written once against it: `answering::marked` (the chrome
  layer's four questions, now the GTK window's too), `copying::copy_command` and `Copied::said`,
  and `finding::{start, searched}` (now `NativeWindow`'s). The default windows run the same code
  moved; `WindowState::viewer` is unchanged, so Qt and C are untouched.
- **On it, the confined GTK window** selects all (Ctrl+A), draws the selection with the GTK window's
  own chrome layer, copies (Ctrl+C) to the clipboard and finds (Ctrl+F, Enter; each step asked for
  once the last is answered). Tests through the window under `xvfb-run`:
  `a_selection_is_drawn_and_copied_from_the_worker_s_answers` (reads the clipboard back) and
  `find_reads_the_document_through_the_worker`. Planted (`Heard` answering no selection) the first
  failed on its claim. `doc/todo/15` now leads with the pointer (drag, links, fields).
- **The clocks (ADR 5070)**: `viewer-device`'s 510 ms reads no clock, stays; the confined Escape
  250 ms bounds are time, stay; the take-back's 5 s is now a verdict (`interrupted == 1`, the draw
  came back by its interrupt); `pdf-script`'s 2 s is time (a wall budget's test), its 5 s sibling a
  step count with a 30 s hang guard; `pdf-model`'s 1 s is the page count, and the clock is gone —
  planted (`closes_a_cycle` false) it failed on 448 958 pages against 3 in 0.47 s (under
  `ulimit -v`). Load: binary plus eight busy loops on `taskset -c 30`: the escape tests 4 of 4, the
  two script tests 4 of 4.

**Gates.** Over `viewer-host viewer-gtk viewer-qt viewer-ffi viewer-core viewer-confined viewer-ui
viewer-device pdf-script pdf-model`: fmt 0, clippy `-D warnings --all-targets` 0 (after one
`assert_is_empty` fix); the gnu lint 0; the four crates' bins 0; nextest `-j 8` under `xvfb-run -a`
of the eight viewer crates 2 107 of 2 107; `cargo test -p viewer-gtk --lib` 70 of 70; `pdf-model`
`syntax_suite` 244 of 244; `pdf-script` `xfa_javascript` (engine) 12 of 12; rustdoc private of
viewer-host and viewer-gtk 0; conformance 0; `state.sh launch` 49 banded, 0 outside.

**Left, in order.** (1) The pointer on the confined window: presses and drags as commands, and an
asked-and-answered round trip for `LinkAt`/`TextAt`/`FieldAt`. (2) `doc/todo/15`'s rows 2 to 5.
(3) `--confined` as the default, then `viewer-qt`.
