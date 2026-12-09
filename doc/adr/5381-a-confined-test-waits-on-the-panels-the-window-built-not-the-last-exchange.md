# 5381 — A confined test waits on the panels the window built, not on the last exchange

Session 2647. Status: **accepted, built**. It moves no ledger row. Code:
`crates/viewer-gtk/src/confined/panels.rs` (`Side::built`), `crates/viewer-gtk/src/confined/tests/panels.rs`.
Context: ADR 5293 (the same class, fixed for the reading test), ADR 5069 (`Heard` holds one exchange's
answers), ADRs 5189, 5294 and 5317 (the panels, the page rows and the opening panel through the worker).

## Context

`a_page_s_row_through_the_worker_is_the_in_process_row` timed out at its two-minute guard in round
2644's full nextest, at a load of 34 to 42, and passed alone. It waited for `heard.has_panels()`.

`Heard` is what *the last exchange* answered. The panels' four answers are asked only by the batch that
wanted them (ADR 5189), so the exchange after that one replaces them with none. `xvfb-run` gives every
test process one display, and another test's window opening or closing sends this window a crossing,
which the window follows with a pointer batch (ADR 5293's finding). One such batch between the exchange
that carried the panels and the test's next look hides them for good. The window was right; the test
checked a moment.

## The sweep

Every wait on `Heard` in `confined::tests` was read against what `Heard::ask` asks:

- **Asked every exchange**, so a later exchange answers them again: the selection, the find, the
  highlight, the focus, the fields, the popups, and the screens while a picture is held up. Waits on
  these (`tests.rs`, `opening.rs`, `pointer.rs`' selection, `filling.rs`, `pressing.rs`) read a state
  the worker keeps, and stand.
- **Asked at one point**: the pointer's three answers. `pointer::hover` already says its point again
  until the answer is for it, and the assertions after it read `Heard` without turning the loop.
- **Asked only by a batch that wants them**: the reading (ADR 5293 moved its test), the panels, the
  opening panel, the page rows and the previews. The rows and previews tests already wait on what the
  window holds (`Side::miniatures`, `Side::previews`, `Side::files`), and the opening panel's test waits
  on `Side::opening`. **The panels were the one left**: three waits and two negative assertions in
  `tests/panels.rs`.

## Decision

`build_panels` keeps, in test builds, the answers it built the panels from as `Side::built`. That is the
state the panels show until they are built again. The three tests wait for `built`, compare rows read
from it with the in-process viewer's, and assert `built` is `None` where nothing may be asked. A release
build keeps nothing it did not keep before.

## Consequences

Measured under one `xvfb-run -a` display with ADR 5293's instrument: eight `while :; do :; done` loops
under `taskset -c 28-31`; each run starts the `viewer-gtk` lib test binary filtered to
`confined::tests::{pointer,filling,tabs,speaking,pressing}` (`--test-threads=2`, same CPUs) in the
background, then runs `confined::tests::panels` on the same CPUs. Before: 6 of 10 runs failed at the
guard, each with "the confined window never heard the panels' answers". After: 20 of 20 runs passed.
