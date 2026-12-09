# 5293 — A test of the confined window's reading reads what was published, not the last exchange

Session 2636. Status: **accepted, built**. It moves no ledger row. Code:
`crates/viewer-gtk/src/confined/speaking.rs` (`reading_of`, `Speaking::published`),
`crates/viewer-gtk/src/confined/tests/speaking.rs` (`published_beside`). Context: ADR 5214 (the
reading through the worker), ADR 5069 (`Heard` holds one exchange's answers), ADRs 5021, 5022 and
5070 (a claim about a state is not held by a wall clock).

## Context

`the_reading_through_the_worker_is_the_in_process_reading` failed once in round 2632's full nextest,
at its two-minute guard: "the confined window never heard the reading's answers". It passed alone.

The test waited for `window.heard.has_reading()`. `Heard` is what *the last exchange* answered, and
the reading's six answers are asked only by an exchange that wants them. Any exchange after that one
replaces `Heard` with answers that carry no reading. Once the window has spoken a reading, it asks for
another only when the page, the viewport or the tree moves. So one later exchange that changes none of
them hides the reading from the test for good.

`xvfb-run` gives every test process one display. When another test's window opens or closes, this
window gets an enter at the display's pointer. The window follows it and sends `Pointer Moved` at
(640, 512), the middle of the 1280 × 1024 screen. The probe log records the sequence: a send with
`reading=true`, its answer with the reading, then three pointer batches. Each pointer batch replaced the
reading's answers before the test loop looked again. The window was right in every step. The test was
checking a moment, not a state.

## Decision

1. `ConfinedWindow::reading_of(answers)` builds a reading as the window publishes it: its title, its
   document's name, its viewport and the page area's origin. `speak` publishes
   `reading_of(&heard)`. In test builds, the window keeps the last reading it gave the bridge as
   `Speaking::published`. That reading is the state an assistive technology reads until the next one.
2. The test waits for a published reading while nothing is out: nothing held and the worker not busy.
   It then compares that reading with `reading_of(&viewer)` over the in-process viewer. Once nothing is
   out, the last reading published is the reading of what the window shows. The window asks again
   whenever what it shows has moved, so a later exchange cannot leave an older reading standing. After
   the client's click, the test clears `published` and waits again in the same way.

The two-minute guard is still only a hang guard. Nothing the test claims depends on it.

## Consequences

Measured under one `xvfb-run -a` display, with eight `while :; do :; done` loops under
`taskset -c 28-31`. Each run starts the `viewer-gtk` lib test binary filtered to
`confined::tests::{pointer,filling,tabs,panels}` (`--test-threads=2`, same CPUs) in the background, then
runs `confined::tests::speaking` on the same CPUs. Before: 3 of the first 6 runs failed at the guard, each after the crossings above. After:
20 of 20 runs passed, with the same crossings arriving. A test build keeps one `Reading` that a
release build does not.
