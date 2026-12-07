# 2600 — The GTK window takes its pages from the confined worker, behind `--confined`

2026-12-07, `pdf-viewer-lane5` on rounds 2591 to 2596 and 2598 (unmerged).

- **The window (ADR 5005)**: `quorra-gtk --confined` opens `viewer_gtk::ConfinedWindow`, which reads no
  byte of the document: `Command::Open` carries the descriptor to `pdf-view-worker`, pages come back
  on both payload arms, marks are drawn on `viewer_host::drawing`'s interruptible thread, and an
  unchanged page's `Arc` is not drawn twice. The exchange runs on a courier thread
  (`confined::courier`), so GTK's thread holds only the `Canceller` and a channel; what the reader
  does while a batch is out is held, the newest `Resize` only. Escape kills the worker and raises the
  drawing thread's interrupt without waiting; a worker that dies unasked is replaced by
  `Resuming`'s decision at the last answered view. Every event the window does not serve is named
  once on standard error, and an encrypted document stops by name.
- **Why there is no hybrid**: a `RenderRequest` carries the interpreted list, so an in-process viewer
  kept for selection or panels would parse and interpret the document on this side as well; the
  window is all-confined or not confined, and so the switch is off by default.
- **The list (ADR 5006)**: selection, find, fields, annotations, panels, accessibility, print, links,
  the prompt, tabs, media, scripts, archive and save each have their messages on the wire already
  but for tabs; what they lack is a viewer behind a pipe in `viewer-host`, which the `NativeWindow`
  trait shared by three windows reads directly. `doc/todo/15` carries the order.
- **The device (ADR 5007)**: the confined window draws marks on the processor, because
  `ReadBack` takes a `RenderRequest` whose token only the worker can mint; making `PageLane` generic
  over `DrawRequest` is the first thing left. The default launch path is unchanged.
- **Tests** (`confined::tests`, GTK under `Xvfb`): both arms and a key turn; Escape against a busy
  worker (returns at once, worker reaped, not restarted); Escape against the drawing thread; a worker
  killed with `SIGKILL` while drawing the fan-out's raster, replaced, reaped, and the reader's
  Escape then ending the second. The fan-out at a GTK-sized viewport crossed as marks and kept no
  worker busy, which is why the breach test sets `viewer-confined`'s own viewport first.

**Gates.** Over `viewer-gtk viewer-confined viewer-host viewer-core viewer-ui viewer-qt viewer-ffi`:
fmt 0, clippy `-D warnings --all-targets` 0; the gnu lint 0; `pdf-sandbox`, `pdf-media-worker`,
`pdf-transform` and `viewer-confined` bins 0; nextest `-j 8` under `xvfb-run -a` of viewer-gtk,
viewer-confined, viewer-host, viewer-core and viewer-ui 1 773 of 1 773; `cargo test -p viewer-gtk --lib
--bins` 66 and 9 of 66 and 9; rustdoc private of viewer-gtk 0; conformance 0 after the record's
gates; `state.sh launch` 49 banded, 0 outside; `state.sh turn` 36 judged, 0 outside.

**Left, in order.** (1) The device lane generic over `DrawRequest` (ADR 5007). (2) The viewer behind
a pipe in `viewer-host`, then `doc/todo/15`'s rows 3 to 6. (3) `--confined` as the default, `viewer-qt`
after it, and only then `doc/todo/10` §6's counting bounds. (4) A dead worker is noticed at the next
batch, not while the window is idle.
