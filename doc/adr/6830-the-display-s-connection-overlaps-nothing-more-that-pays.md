# 6830 — The display's connection overlaps nothing more that pays

Session 2828. Status: **accepted** (measured; no code changed). Principle 2 ("'Genuinely' is
decided by measurement, never by assumption"; time to first page is a gate). ADRs 0185, 1531,
1855, 6238, 6239. Code read: `crates/viewer-ui/src/bin/quorra.rs` (`main`),
`src/bin/quorra/window.rs` (`resumed`), `src/bin/quorra/surface/bring_up.rs`,
`raster/crates/raster-gpu/src/device/construct.rs` (`build`), `crates/viewer-host/src/loading.rs`
(`Ahead::draw_beside`).

## Context

ADR 6238 named `EventLoop::new`, the display server's connection, as the next lever on the
window's launch path. It read 45.5 to 174.9 ms. `winit` makes that connection on the main thread,
so the only lever is to move work off the main thread or to reorder it, so that independent work
overlaps the connection.

## Measurement

Release `quorra --trace=launch` on `doc/PDF20_AN001-BPC.pdf`, on an `Xvfb` display, at 1-minute
loads of 22 to 92 (never under the walks' 32). Here is what each step does around the
connection:

- **Before it, on the main thread**: the arguments (0.3 ms), `Chrome::new` (3.6 ms) and
  `App::new` (0.015 ms). The document's open with page one's interpretation, and the graphics
  instance, already run on threads of their own (ADRs 0185, 1531). The instance's join reads
  0.2 ms after the window, so it is finished before the window needs it.
- **Inside it**: `strace` shows `winit` loading the X libraries, waiting on the server's replies,
  and parsing the locale's Compose table twice (once for Xlib's input method and once for
  `xkbcommon`). All of this happens inside the call.
- **After it**: the window (0.6 to 1.2 ms), then the device (31 to 54 ms, almost all of it
  `request_device`), then the surface configured with the ground put up (58 to 109 ms), then the
  document joined (4 to 9 ms). The document thread's read does not wait for the window:
  `draw_beside` looks for the window only after `GLIMPSE_AFTER`, and this page is read sooner.
- **The device cannot be hoisted**: the adapter is chosen as compatible with the surface, and the
  surface needs the window. On this display the RX 580 has no DRI3 presentation, so the adapter
  chosen is llvmpipe. A device requested before the window would be on the wrong adapter, and on
  a shared card it would take the device for nothing.

The only independent work waiting behind the connection was therefore `Chrome::new`. It was built
on a scoped thread, started before `EventLoop::new` and joined after it. Two interleaved sets of
nine launches each (A main, B the overlap) read as follows, in milliseconds to first present:

| set | A min | B min | A median | B median |
|---|---|---|---|---|
| 1 (load 34 to 55) | 435.2 | 434.1 | 815.1 | 750.8 |
| 2 (load 47 to 53) | 526.7 | 493.8 | 568.3 | 733.7 |

## Decision

**The overlap is not merged.** It can save at most the 3.6 ms that `Chrome::new` costs, and the
two sets disagree about its sign by tens of milliseconds. ADR 6239's reasoning stands with the
connection now measured beside it.

## Consequences

What is left on the window's path depends on the window: the device, the surface's first
configure, and the first frame (184 to 305 ms of its own on llvmpipe, which `launch_path` holds).
The connection itself can be reopened by a desktop's reading. A desktop has a session's compose
table and a DRI3 device, so it differs from this display on both counts. Any proposal to start a
device before the window must first answer the adapter question above.
