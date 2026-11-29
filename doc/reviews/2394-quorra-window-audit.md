# 2394 — The reference window audited: `quorra` and `quorra-confined`

A read-only audit on main at `7c762306c`. I worked in the worktree `pdf-viewer-audit6`. Nothing was
built, run or fixed. The round read `viewer-ui`'s two binaries: the launch (`quorra.rs`), bring-up
and device adoption (`surface/`), dispatch and the turn, the title, the wheel and the keys, and
`quorra-confined`'s window, input, device and events. It also read `viewer-device`'s lane, its
processor half and its window, `viewer-host`'s loading, wheel, keys and native-window title, and
the GPU lock's seam in the tests and the drive. ADRs 1811, 1831, 2274, 2290, 2308, 2360, 2663, 2664,
2675 and 3984 were the yardstick, with principle 2's launch rules. The findings are in
[`2394-quorra-window-audit/findings.json`](2394-quorra-window-audit/findings.json), in review 2038's
schema as the recent audits extend it: **11 findings, none high, 5 medium, 6 low**. No owner
question was needed.

Set aside as already filed: 2307-S01 and S11, 2309-P03 to P10 (the launch path's figures and
serial steps), 2317-C05 and C10, 2338-V03 and V04 (closed by 2353), 2342-H01 (the toolkit and C
windows' half of U02), 2346-Q01 to Q15, 2375-F01 to F13 (typing and the wheel's aim), 2385-W01 and
W09, and 2316-R03 and R04.

## The findings, in order of what they cost a reader

- **U01 (medium).** Two title composers overwrite each other. Any `retitle` after a `Reported`
  page removes the "incomplete" count, and with it ADR 2290's declined pages. An edit's `Dirty`
  is enough to do it. The incomplete title, in turn, drops the unsaved mark and Table 147's
  `/DisplayDocTitle`.
- **U02 (medium).** A device that never came up, or could not be grounded, leaves both windows
  drawing every page on the processor. They say so on standard error only. The toolkit windows
  title the same state with `NO_DEVICE_TITLE` (ADR 3984).
- **U03 (medium).** A frame neither lane drew is titled "drawn on the processor". `Landed::refused`
  reaches standard error only.
- **U04 (medium).** Only `GoTo` and `Tick` leave the loop thread. A link click, an outline row, a
  find hit, or a scroll or zoom that uncovers an unread page reads it inside `Viewer::handle`, and
  the window answers nothing meanwhile. The cause is the shared `may_turn`, so the toolkit windows
  have the same gap.
- **U05 (medium).** `tools/drive-windows.sh` starts every window unpinned and unlocked. On this VM
  that is the shared RX 580, for each window's whole life: ADR 2675's corruption shape.
- **U06 (low).** `/CenterWindow` on Wayland is a silent no-op in `quorra`. The shared placing
  decision says it and titles it.
- **U07 (low).** `quorra`'s wheel is not ADR 2274's row: 16 device pixels a line, and whole
  zoom steps only.
- **U08 (low).** `quorra-confined` has its own key table and wheel. Shift+arrows turn pages instead
  of retracing, and Ctrl+wheel does not zoom. It also copies `viewer_device::lane::swapchain`.
- **U09 (low).** `quorra-confined` types and saves, but drops `Dirty`. Unsaved typing is lost on
  close without a word.
- **U10 (low).** No `pre_present_notify`, with a FIFO acquire on the event thread. On Wayland the
  redraws are not aligned with frame callbacks, and an acquire can block the loop.
- **U11 (low).** A panic while the driver loads panics `quorra`, where `quorra-confined` falls to
  the processor out loud. The two bring-ups disagree on ADR 0221's own case.

## What held

The launch path waits for no warmth. `bring_up` joins only the instance thread, `ground()` is the
only configure, the pipelines are noticed after the fact (`settling.rs`), and the document's join
is bounded by `WARN` or `GLIMPSE_AFTER` (`Loading::wait_within`). No shipped path takes the GPU
lock, so none can hold it across a frame wait or a build. The clock gates' holds
(`launch_path.rs` phases) start before their clocks and end at the phase's return, as ADR 2664
argues. The `first-page` phase's hold covers the document thread's processor work by design. The
idle-build test's one-second sleep under a device-life hold (`viewer-device`
`renderer/thread.rs:520-523`) waits for device work, which is what it measures. Swapchain states
are classified once and tested without a device (`lane.rs`). The lane's prediction is said in the
title and on the terminal when it changes (`device_adoption.rs:159-189`).

## Fix groups, in order

1. **window-title** (U01, U02, U03, U06, U09): one composer per window, built from one list of
   notes, as `NativeWindow::title_notes` is. It carries `NO_DEVICE_TITLE`, the refused frame, the
   uncentred note and the unsaved mark.
2. **loop-thread** (U04, U10, U11): `may_turn` widened to every command that can bring an unread
   page on, through `handle_unread` and `read_out`. Then `pre_present_notify`, and the instance
   join as a sentence.
3. **gpu-lock** (U05): the drive pins lavapipe by both halves (ADR 2663), or runs its device steps
   under `with-gpu-lock`, and a conformance check holds every launch line to one of the two.
4. **input-rows** (U07, U08): both binaries read `WheelTravel`, `ZoomTravel` and
   `viewer_host::keys::meaning`, and `quorra-confined` calls `viewer_device::lane::swapchain`.

## Not read

`chrome.rs` and `chrome/rich.rs`, beyond the title; the panel's drawing; `composer.rs` and
`processor_frame.rs`'s drawing; `viewer-device`'s `stale` reprojection and `read_back`;
`quorra-confined/screen.rs`, `exchange.rs`, `asking.rs` and `pricing.rs`'s arithmetic; accessibility
(`access.rs`); and the media window's video path. Whether a `Swapchain::Wait` on the last owed
frame is retried under `ControlFlow::Wait` was not settled, and it is worth a fix round's look.
