# 5245 — A closed confined window lets its device go, before the process leaves `main`

Session 2630. Status: **accepted, built**. It cites no clause and moves no ledger row. Code:
`crates/viewer-gtk/src/confined/tabs.rs` (the strip's `close-request`),
`crates/viewer-gtk/src/confined/tests.rs` (`page_one_s_marks_are_drawn_on_the_graphics_device`).
Context: ADR 0018 (a thread inside the driver must not outlive its device), ADRs 2903 and 2911 (the
last `SIGSEGV` read from cores), ADR 5023 (the confined window's device lane), ADR 5214.

## Context

In round 2626's nextest, `viewer-gtk`'s `page_one_s_marks_are_drawn_on_the_graphics_device` printed
`ok` and its process then died of `SIGSEGV`. Round 2626 named the accessibility bridge's thread as the
suspect. The test was run alone in a loop on the RX 580, under `xvfb-run -a`, with `ulimit -c
unlimited`:

| build | runs | passed | `SIGSEGV` | other |
|---|---|---|---|---|
| main `02b2648a9`, before the bridge | 300 | 278 | 21 | 1 `SIGABRT` (`free(): chunks in smallbin corrupted`) |
| round 2626 `1e276b4fe` | 200 | 186 | 14 | 0 |

So the defect predates the bridge, and the bridge is not the cause. `gdb -batch` was run on all 36
`SIGSEGV` cores and the `SIGABRT` core. Each shows the same two threads. The main thread is in
`__run_exit_handlers`, inside `libgallium`'s exit handler. The other is `raster-warm-up`, in
`PipelineStore::warm_compute_lane`. It is creating a compute pipeline (`create_descriptor_set_layout`,
crashed inside `libVkLayer_khronos_validation`), or it is freeing memory into a heap the exit had
already started to tear down.

**The defect is ours.** The driver did not crash on its own. A device joins its warm-up thread when it
is dropped (ADR 0018), and the warm-up compiles the compute lane once the first frame is complete.
This test's device was never dropped. The window's `Rc` stays in the strip's `documents`, a cycle
that only the window's `close-request` breaks, and the test never closed its window. The test
returned about as soon as page one was shown, so `main` exited while the lane was still compiling
inside the driver.

## Decision

1. **The strip's `close-request` lets the device go itself.** It takes the spare lane and each
   document's lane (`lose_the_front`) and drops them there. Before this change the device was freed
   only when the last `Rc` to its document went, and an `Rc` the process leaks keeps it alive. Dropping
   it joins the device's thread, which joins the warm-up. The program's own exit already happened after
   the close; now it does not also depend on the reference graph unwinding.
2. **The device test closes its window the way the reader does** and asserts that the lane is gone. A
   planted change that skips taking the document's lane fails that assertion.

Afterwards, with the same loop and the same binary: alone, **300 of 300 passed, no crash**; beside
twelve busy loops and the other lanes' load, **300 of 300, no crash**.

## Consequences

- A close now waits on GTK's thread for whatever compile is still in progress, up to the four compute
  pipelines. Each takes milliseconds on RADV. The process could not end before that wait was over
  anyway.
- Any other test that brings up a device and lets its process exit holds the same hazard. The
  in-process window's tests do not bring one up (the binaries are `device_lane`'s only callers), and
  this is the confined crate's only device test.
- No `atexit` hook or global join was added in `raster-gpu`. The rule was already ADR 0018's, and the
  fix is to drop the device, not to make a device that is never dropped safe.
