# 2644 — The confined window shows a clip's pictures and its poster

2026-12-09, `pdf-viewer-lane5`, branch `round-2644` on main `9500a5158` (round 2641, merged while this
round worked). `runnable.rs` is still not on main (round 2638 has not merged), so the write-then-run
site in `confined.rs`'s tests is unchanged.

- **The pictures (ADR 5357)**: `host/pictures.rs` and `host/media_window.rs` were `impl Host` blocks.
  They are now the `ShowsPictures` trait's default methods and generic functions, which both windows
  implement. That covers the picture over Table 294's `/W` 3 rectangle, the controller bar, the
  posters, the look timer, the bar's press, the wheel over a `/F 3` picture, and the floating or
  full-screen media window. The decoding thread's wake keeps one call per window, of either type.
- **The rectangle**: each batch names the annotations a picture or poster is over (`Batch::screens`).
  The courier asks `Query::Screen` of each in the same exchange as the frame, `Heard` answers only
  those, and the window holds the pictures up again after every exchange. A clip or poster that
  starts asks for an exchange with no command in it.
- **The window**: the hearing is `of_a_window_opening_windows(SCREENS)`, and the opening sends
  `ShowsVideoHere` and `OpensMediaWindows`. Escape stops the clip before the worker, Space resumes it
  before it turns the page, a synchronous movie or sound holds the keys and the pointer, and a tab's
  close ends its clips. `Event::Poster` is served. Only scripts, the archival conversion and a fresh
  copy are still unserved.
- **Tests**: `confined::tests::pictures` has two. In the first, a clip's own pictures go up in order
  over the rectangle the worker answered, and Escape takes them down and keeps the worker. In the
  second, a poster is up until the movie plays in its place, and the bar's press pauses it. The seven
  in-process `shown_here` tests pass after the refactor. Planted: `Batch::screens` left empty fails
  both, at "held up the clip's last picture" and "held up the poster".
- **The poster's race**: a poster is decoded after the exchange its event came in, so the batch sent
  at the event could not name it. It passed under nextest and failed under `cargo test`. Now, after
  each look at the player, the window asks again where the annotations held up differ from the ones
  the last batch asked about (`ShowsPictures::looked`).
- **Ledger**: §13.4 stays `implemented` and gains the two tests and the code. `doc/todo/15`'s row 1 is
  now scripts.

**Gates.** Over `-p viewer-gtk -p viewer-qt`: fmt 0, clippy `-D warnings --all-targets` 0, bins 0,
`viewer-gtk --lib` 0 (114 passed), rustdoc 0. Nextest under `xvfb-run -a`: the first run had 219 of 219
passed. After the race fix, one run had 218 passed, with
`panels::a_page_s_row_through_the_worker_is_the_in_process_row` timing out at load 34 to 42. The test
reads `heard.has_panels()`, which the next exchange replaces. That test passed three times alone, and
the final run had 219 of 219 and no difference against `expected-failures-current.json`. Conformance 0.

**Trap.** An answer about something decoded on another thread is owed an exchange when it appears.
