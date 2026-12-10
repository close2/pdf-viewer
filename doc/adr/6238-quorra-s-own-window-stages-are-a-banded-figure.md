# 6238 — `quorra`'s own window stages are a banded figure

Session 2754. Status: **accepted and built**. Principle 2 (*Startup time is a first-class
requirement*; time to first page is a gate). Review 2309's P04; ADRs 1969, 2125, 2662, 2664, 2741,
5223, 6239.
Code: `crates/viewer-ui/tests/window_stages.rs`; `crates/viewer-host/tests/toolkit_launch/
launch_machine.rs` (the display, the cores and the load, split out of `toolkit_launch/mod.rs` so
both harnesses take one copy); `crates/viewer-ui/src/bin/quorra.rs` (the `window state` step);
`crates/viewer-ui/src/bin/quorra/timing.rs` (a step after the table is printed is not kept).
Bands: `doc/checks/window-stages.toml`, `doc/checks/machines/*/window-stages.toml`. The gate's
line: `tools/batch.sh`'s `t2-window_stages`, `tools/state.sh`'s toolkit section, `tools/bands.sh`
and `tools/bands.py`'s `window` gate. The session worked in `~/scratch/agent/r2754/`; the
readings are in the table below and above each band, and the gate reproduces them.

## Context

`launch_path` measures time to first page in a headless child. What `quorra`'s window does
around that was in no banded figure: the arguments and the sound helper's lookup, `Chrome::new`,
`App::new`, `EventLoop::new`, the window, the surface, and the panel's lists at `Event::Opened`.
`quorra --trace=launch` already printed each as a step of its table.

## Decision

1. **A gate of its own reads the table**: nine fresh windows on `doc/PDF20_AN001-BPC.pdf`, on an
   `Xvfb` the harness starts, each killed when its table is printed. This is the toolkit
   windows' method on their machinery (ADR 2125).
2. **Two figures**. `window_stages_ms` is the sum of the own durations of `arguments`,
   `chrome fonts`, `window state`, `event loop`, `window` and `surface configured`.
   `panel_lists_ms` is `panel lists` (ADR 6239). The device's steps and the document's join are
   left out, because `launch_path` bands both.
3. **`window state` is a new step** between `App::new` and `EventLoop::new`, so that `event loop`
   holds nothing of this program's.
4. **Bands by ADR 1969's rule over kept readings** (ADR 2741). The server VM's RX 580 row rests on
   one reading, taken at a load of 46.2 against a ceiling of 48: `186.0 .. 262.7` and
   `0.46 .. 0.66`. Five runs above the ceiling kept nothing. The other two machines state `none`
   (ADR 5223).

## What the figure shows

Quickest of nine per run, in milliseconds, at loads of 46 to 102:

| step | across six runs |
|---|---|
| arguments | 0.17 to 0.23 |
| chrome fonts (`Chrome::new` and two thread spawns) | 2.36 to 3.23 |
| window state (`App::new`) | 0.010 to 0.016 |
| event loop (`EventLoop::new`) | 45.5 to 174.9 |
| window | 0.48 to 0.87 |
| surface configured | 55.8 to 87.3 |
| panel lists | 0.47 to 0.79 |

**`EventLoop::new` is the window's own cost**: the display server's connection, under `Xvfb`, and
it moves with the load more than any other step. On this display the surface has no DRI3, so its
figure is the fallback presentation's. Both are what a window on this display meets; a desktop's
are another machine's bands.

## Consequences

A slower window step now fails a band of its own instead of hiding in a launch nobody times. The
next lever on the window's path is `EventLoop::new`, not the two steps review 2309 named (ADR 6239).
