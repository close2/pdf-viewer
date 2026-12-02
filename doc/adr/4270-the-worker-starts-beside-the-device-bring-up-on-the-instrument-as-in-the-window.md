# 4270 — The worker starts beside the device's bring-up, on the instrument as in the window

Session 2458. Status: **implemented**. Context: ADR 4256 (the open's fixed 9 to 10 ms), ADR 0597
(the boundary's first price), ADR 1539 (`quorra-confined` opens on a thread of its own), principle
2's launch rules. It cites no clause and moves no ledger row.

## Context

ADR 4256 named the worker's start — its spawn, its confinement, its greeting — as the fixed part of
the confined open, and asked that it leave the open's clock by starting beside the device's
bring-up. **`quorra-confined` already starts it there**: `main` calls `Host::anticipate` right after
`Host::new` spawned the instance thread, and the opening thread starts the worker before it opens
anything. The worker is needed for page one, so this is not eager work under principle 2; it is the
overlap the in-process window makes with its own open. What did not start it there was the
instrument: `examples/confined_against_in_process` brought the device up before its clock in both
arms, and then started the worker on the clock.

## Decision

**The instrument starts the worker on a thread as the device comes up**, as the window does, and
its open's clock carries only what of the start the bring-up did not cover. Two figures are printed
beside the others so that nothing is hidden by the overlap: `worker_start_ms`, the start's own cost
on its thread, and `worker_wait_ms`, the part of it left on the open's clock. A start that outgrew
the bring-up would show in the second and in `cold_open_ms` both.

## Consequences

- No host code changes: the window's shape was already this one. The confined host's own launch
  trace (`--trace=launch`) prints the worker's start beside the device's, as before.
- ADR 4272 has the readings, and with them how much of the bring-up the start uses.
