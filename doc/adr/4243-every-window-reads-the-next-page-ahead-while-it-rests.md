# 4243 — Every window reads the next page ahead while it rests

Session 2452. Status: **implemented** in `viewer-host`'s shared window, GTK, Qt and the C ABI.
Context: `doc/questions/A1203` (the owner's Option 1: "started only after page `N` has presented,
running on a dedicated thread, cancelled on any incoming command"); ADR 4227 (the core's
`Viewer::read_ahead`, and `quorra` taking it); ADR 1920 (what of a native window is shared); ADR
2344 (a turn's read off the toolkit's thread, whose shape this follows).

## Context

ADR 4227 built the read ahead in the core and in `quorra` only, and named the rest as not yet
taking it: the toolkit windows, the confined worker (ADR 4244) and the C ABI.

## Decision

**One provided method on `NativeWindow`, `read_ahead_at_rest`, and each window says when it
rests.** GTK's `pump` and Qt's `drain` call it once their queue has run dry and their refresh is
asked for — `quorra`'s `come_to_rest`, which reads ahead where its loop is about to wait with
nothing owed. The C ABI's window has no pump of its own: its caller's loop is the pump, so the
caller says it rests through `quorra_window_idle` (the Windows host from `Settle`, once nothing
is owed; the C driver whenever the interval says -1).

- **After the screen's pages are presented**: the core hands nothing out before
  (`Viewer::read_ahead`), and the window asks once per frame it answered (`frames_answered`), so a
  read a command cancelled is not started again before the next frame goes up.
- **On its own thread**: `viewer_host::loading::ReadingAhead`, a thread named `read-ahead`,
  joined by the drawing look (`take_the_drawn`) once it has ended; the look runs every
  `READ_AHEAD_POLL` (4 ms, a quarter of a 60 Hz frame) while the read is out, because nobody
  waits on it.
- **Cancelled by any input**: every command reaches `Viewer::handle`, which cancels it; nothing
  is started while a turn's read is out, a command waits behind one, or a search reads pages.
- A read whose thread panicked keeps nothing and is said on the trace, as `quorra` says it; the
  turn onto the page reads it where what it meets can be told.

## Consequences

- `viewer-ffi`'s `an_idle_window_reads_the_next_page_ahead_and_the_turn_finds_it`: after the idle
  notice and the tick that takes the read in, the turn hands no read out, where the same turn on
  a window that was not told it rests does; it fails with `Window::idle` emptied.
- One more C entry point (`quorra_window_idle`), in the header, the interop and the C driver. The
  Windows host's build was not run here (no Windows toolchain on this machine).
