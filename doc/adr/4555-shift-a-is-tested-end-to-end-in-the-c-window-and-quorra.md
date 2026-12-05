# 4555 — Shift+A is tested end to end in the C library's window and in `quorra`

Session 2539. Status: **accepted**, built. Context: ADR 4441; record 2522 ("no window-level test
drives the C window's or `quorra`'s Shift+A").

## Decision

Each window gets one test that runs the whole path and reads the result back, rather than one
that stops at the worker's process number:

- `viewer-ffi` `window::archive_tests`: a `Window` opened on a copy of the application note with
  a conversion chosen, Shift+A pressed, `tick` turned as a caller's timer turns it until the
  conversion is taken, then the file `archiving::beside` names read and opened as a document.
- `quorra`'s headless driver (`window/headless.rs`): the same, through `App::pressed` with Shift
  held and `take_the_answers`, where the window's loop takes a conversion's end.

Both assert that the grant left a conversion **running**, which only the worker route does: a
missing worker puts a question and starts nothing (ADR 4443). The worker's own process number is
the runner's test, which both windows share.
