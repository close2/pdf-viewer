# Q1296: May CLAUDE.md's machine section say what the machine measures today?

Asked by round 2365 (review `doc/reviews/2365-navigational-documents-audit.md`, findings B02, B03
and B10). This blocks nothing; rounds do not edit CLAUDE.md.

## The situation

`CLAUDE.md`'s *Processor and memory* paragraph says the slice is `Delegate=yes` and memory is
"capped at 70 GiB (`MemoryHigh=66G`) with **no swap** — a walk past the cap is killed, not
slowed". Read on 2026-11-29: the slice's `memory.high` is `max`, `memory.max` is 70 GiB,
`memory.swap.max` is 16 GiB, a 32 GiB zram device is active, and `systemctl` reports the slice's
`Delegate=no` (the user manager's service, which this user owns, carries the delegation). Its GPU
paragraph says the device is "serialised on an exclusive `flock`"; `with-gpu-lock` has served
waiters in arrival order from a ticket queue since 2026-11-18, and a bare `flock` jumps that queue.

Separately, `doc/environment.md`'s machine section still describes the notebook (Arch, Radeon
890M, user `AI`, "Hand a run on the real GPU to the user"), and `doc/PLAN.md` §7 points at it.

## The options

1. **The owner edits the two sentences** to the measured values (70 GiB max, 16 GiB zram swap, no
   MemoryHigh; the queue beside the flock), and a documentation round moves the VM section into
   `doc/environment.md`, leaving CLAUDE.md the pointer its table already gives. This is the
   round's recommendation.
2. **The owner allows a documentation round** to make both edits, CLAUDE.md included.
3. **Leave CLAUDE.md**, and let the documentation round correct environment.md and PLAN.md only.
