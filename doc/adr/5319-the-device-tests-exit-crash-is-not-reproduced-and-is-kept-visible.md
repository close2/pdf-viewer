# 5319 — The device test's exit crash after a long wait for the lock is not reproduced, and stays visible

Session 2639. Status: **accepted**. It cites no clause, moves no ledger row and changes no code.
Context: ADR 5245 (the last exit crash of this test, ours, fixed), ADR 0018 (a driver thread must not
outlive its device), ADR 2675 (the device holds the shared lock for its life), ADR 3093 (the ticket
queue).

## Context

Round 2633 saw `viewer-gtk`'s `confined::tests::page_one_s_marks_are_drawn_on_the_graphics_device` print
`ok` on the RX 580 and its process then die of `SIGSEGV`: once in a full nextest and once in three
nextests of it alone. Both crashing runs took 15 and 18 seconds where the test takes under one, so
both waited for the shared lock behind another user's device work. Neither left a core: the shell
that ran them had `ulimit -c 0`, and the kernel's `core_pattern` is `core`, beside the test.

## What was done

The test was run with `ulimit -c unlimited`, each run in a directory of its own so a core would stay:

| build | how | runs | `SIGSEGV` |
|---|---|---|---|
| main `b71167fb3` | alone, in a loop | 30 | 0 |
| main `b71167fb3` | two loops at once beside twelve busy loops | 60 | 0 |
| main `b71167fb3` | each run started while another process held the lock for six seconds | 10 | 0 |
| main `b71167fb3` | `cargo nextest` of the test alone | 30 | 0 |
| round 2633's `render-raster` diff on main | alone, and through nextest | 30 + 20 | 0 |
| round 2633's `render-raster` diff on main | two loops beside twelve busy loops, the other lanes' load and lock waits of 10 s and more | 200 | 0 |

No run crashed, so there is no backtrace and no frame to name. What of ours could act at exit was
read again: the close takes every lane and drops it on GTK's thread, which joins the device's thread
and through it the warm-up (ADR 5245), and the test asserts the lane is gone; the lock's sections are
counted per process and released at the device's drop; GTK under Xvfb draws through llvmpipe, not on
the card. Nothing there is wrong.

## Decision

- **No change, and no mask.** A workaround with no frame to aim at — a sleep before exit, a
  `process::exit` past the destructors — would hide the next crash rather than explain it.
- **It cannot pass silently.** nextest reports a signal after `ok` as the test's failure, as it did
  for round 2633, so the next occurrence is seen.
- **The next occurrence is to be caught with a core**: a round that sees it re-runs the test in a
  loop with `ulimit -c unlimited` in a scratch directory and runs `gdb -batch -ex "thread apply all bt"`
  on the core, as ADR 5245 did, before anything is changed.
