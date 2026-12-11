# 6318 — The sandbox's processor clock is read no more often than it can refuse

Session 2764. Status: **accepted**. Context: `CLAUDE.md` principles 2 and 3 (budgets against
pathological content, and never a timeout in place of a cause); the worker's processor budget and wall
ceiling as `pdf_sandbox::clock` states them. Code: `crates/pdf-sandbox/src/clock.rs` (`Allowance::began`,
`Allowance::next_wait`, `Readings`, `TICK`), `crates/pdf-sandbox/src/lib.rs` (a `Readings` on each
connection, `start_on` for each request). Tests (Linux only, as the reading is):
`clock::tests::a_request_younger_than_its_budget_is_waited_for_without_a_reading`,
`a_request_within_a_tick_of_the_last_reading_starts_from_it`, and
`a_request_that_spent_its_processor_budget_is_timed_out` restated for the new wait.

## The finding

`GHOSTSCRIPT-688696-0.pdf` never finishes its first page (killed at 150 s). Profiled, one rayon thread,
release `safedocs survey`: `pdf_sandbox::clock::processor_time` held 14.8 % of a 35 s profile and 20.9 % of
a fixed 30 s one (inclusive), beside the CCITT decodes it was timing. Under `strace` a request of 146 bytes
answered in 57 cost three readings of the worker's `/proc/<pid>/stat`, nine system calls each, and the
page's sixteen-pixel CCITT tiles are decoded one request after another: the clock was read three times a
request, whatever the request could have cost.

## The decision

The budget and the ceiling are unchanged; what changes is when the clock is read.

1. **No reading before the budget could have been spent.** A worker spends at most `threads` times the
   wall time that passes, so until `processor / threads` of wall clock has passed since the request
   began no reading could refuse it. `next_wait` waits that long unread (at least one `TICK`, at most the
   wall clock left), and a request answered sooner never reads the clock in its wait at all.
2. **A request sent within one `TICK` (10 ms) of the worker's last reading starts from that reading**
   (`Readings`, one per connection). It is charged at most one tick per thread of the worker's past: the
   resolution `/proc` counts in, which a reading of its own is no closer than.

A request that does spend its budget is still refused as `Ended::Spent`, by a reading taken once the budget
could have been spent, and the wall ceiling still stalls one that waits past it.

## What it costs, and what it buys

A fixed interval rather than a page, because the witness never finishes: the first 30 s of
`safedocs survey`, release, one rayon thread, 1.9 GiB data limit, the base build against this one.

| 30 s of `GHOSTSCRIPT-688696-0.pdf` | base | after |
|---|---|---|
| requests written to the worker (`strace -f -c`) | 9 509 | 27 446 |
| `/proc` openings (`openat`) | 28 569 | 2 742 |
| readings a request | 3.00 | 0.10 |
| `processor_time`, inclusive share of `perf` samples (no `strace`) | 20.9 % | 0.9 % |
| `decode_ccitt`, inclusive | 24.5 % | 15.7 % |

Under `strace` the throughput gain is overstated, since every system call is slowed; the share without it
is the figure for the clock itself. The page now reaches its compositing inside the 30 s
(`render_cpu::groups::composite_window` 3.9 % → 25.4 %). `GHOSTSCRIPT-692627-0.pdf` wrote 100 requests in
30 s on both builds (`/proc` openings 443 → 223): its cost is elsewhere.

## What this leaves

Neither witness finishes inside 150 s (688696: 150.12 s, 368 MiB; 692627: 150.14 s, 834 MiB): both are
compositing-bound, and that is the next cause to take, never a timeout.
