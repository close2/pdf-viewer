# 6695 — The confined worker's threads beside the pool are counted, and a refused one is said

Session 2811. Status: **accepted**. Context: CLAUDE.md principle 3 (the confined worker's
address-space budget) and principle 1 (a refusal is typed and said); review 2317 finding C08; ADRs
0846, 1543, 1554, 1871, 4227. Code: `crates/viewer-confined/src/worker.rs` (`BESIDE_STACK`,
`BESIDE_STACKS`, `message_budget`, `Preparing::start`, `ReadingAhead::start`),
`crates/viewer-core/src/viewer/anticipation.rs` (`Preparation::document`). Tests:
`worker::tests::a_preparation_refused_its_thread_is_said_and_the_worker_goes_on`,
`worker::tests::a_message_budget_leaves_room_for_two_copies_a_page_and_the_pools_stacks`.

## Context

`Preparing::start` began each document's preparation with `std::thread::spawn`, which panics where
the process is refused a thread — and a confined worker near its `RLIMIT_AS` ceiling is exactly such a
process; the drawer beside it already used `Builder::spawn_scoped(..).ok()` for that reason.
`message_budget` counted the pool's stacks and none of the three threads beside it: the drawer, the
preparation and the read ahead. And a preparation was started for every open while an earlier one
read on, so how many preparation stacks were live had no bound. The premise held. Failing first: in a
child process whose soft `RLIMIT_AS` was lowered to half a mebibyte above what it occupied, the start
panicked, "failed to spawn thread: … Resource temporarily unavailable".

## Decision

- **A `Builder` spawn on a stated stack**, `BESIDE_STACK` (the standard library's own 2 MiB). A
  refusal is said as `Event::Reported` about the document, page `None`, carrying the system's error,
  in the next events frame; the worker goes on, and the outline and the page tree are read where they
  are first used — what a preparation that ended without an answer already meant.
- **One preparation at a time.** While an earlier document's thread still reads, no second starts and
  the new document is read on first use. A thread cannot be stopped, and only a bounded number of
  stacks can be counted; stopping a superseded preparation by a flag it checks would need
  `Preparation::run` to take one, and is left by name.
- **The read ahead's spawn states the same stack**, and `message_budget` subtracts `BESIDE_STACKS`:
  one drawer on `RASTERISING_STACK`, one preparation and one read ahead on `BESIDE_STACK`.
- `viewer_core::Preparation::document` names the document a host says something about.

## Consequences

- The largest message a worker reads is smaller by the 6 MiB of `BESIDE_STACKS` over `COPIES_OF_A_MESSAGE`.
- A document opened while the previous one's outline is still being read loses its background read,
  and pays for it on first use; the result is the same.
