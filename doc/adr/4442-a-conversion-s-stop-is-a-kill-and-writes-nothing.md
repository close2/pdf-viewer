# 4442 — A conversion's stop is a kill, and writes nothing

Session 2522. Status: **accepted**, built. Context: `doc/questions/A1751` ("a stop that terminates
the worker"); `confined_transport::Canceller` (why a cancel is a kill); ADR 3812 and round 2512's
sinks (`commit`, `discard`); ADR 4441.

## Decision

- **Shift+Escape stops the conversion running** in every window (`WindowAct::StopArchive`,
  `QUORRA_ACT_STOP_ARCHIVE` 28 in the C header). It cancels the worker's `Canceller`, which
  `SIGKILL`s it; the window says what it stopped, and then that nothing was written. With no
  conversion running the key keeps Escape's meaning: the selection is cleared (in
  `quorra-confined`, Escape's abort). Shift, for `Print`'s reason in the key table: Escape
  unshifted already has three rows.
- **Nothing is written by a stopped conversion.** The window's sinks stage a pass in memory and
  hand it to the window only at `Sinks::commit`; a pass that was not committed, and an output the
  verb took back with `discard`, never reach it, and a conversion whose canceller was cancelled
  sends `Arrived::Stopped` instead of a result.
- A conversion running in this process after a missing worker was accepted (ADR 4443) cannot be
  killed; its stop throws the result away when the thread ends, and says that it cannot end it
  sooner. The window stays busy until then.
