# 4563 — A pool of decoder workers does not bring `22060` inside its band, and is not kept

Session 2541. Status: **accepted**. Context: the owner's `doc/questions/A1727` ("build a small
decoder-worker pool (`Q1609` construction 3) only if `22060_A1_01_Plans.pdf` still misses its
band"); `doc/questions/Q1609`; ADR 4562 (it still missed); `CLAUDE.md` principle 2 ("Nothing
eager", and parallelism "decided by measurement, never by assumption").

## The construction

`Sandbox` held one `Connection` behind a mutex, so the requests of a page's images queued. The pool
replaced it with the idle workers and a count of the live ones, behind one mutex and a condition
variable. A request takes an idle worker. Where there is none and fewer than the pool's size are
alive, it starts one outside the lock. Otherwise it waits for one to be handed back. A worker that
fails a request is dropped and counted out, as before. The size was `min(4, the caller's rayon
threads)` for the shared sandbox, so as many frames decode at once as in place. A sandbox made for
a budget of its own (`with_timeout`, `whole`) kept one worker. A unit test held that one request
at a time starts one worker, and that a second starts only while the first is busy.

## What it costs, said before it was measured

- **At launch, nothing.** No worker starts before a request, and a second starts only for a
  request that finds every live one busy. A document whose images decode one at a time starts
  one, as now. A probe that started ten workers one after another took 2.6 to 5.0 ms for each,
  from the spawn to the handshake read, on HEAD's worker. On this round's worker the same probe read
  3.7 ms and then 6 to 1224 ms, run straight after under the same hold at a load of 19. Nothing
  in the change touches the start, so the spread is the machine's. It is still the figure a second
  worker can cost on a turn.
- **In memory**, an idle worker holds about 3 MB resident (2.9 to 3.1 MB over ten). Each worker
  that has decoded a large frame also keeps a region of up to 128 MiB (ADR 4503), so four hold up to
  512 MiB of shared memory between pages. Each has its own 1 GiB address-space ceiling, so four
  decoding at once may use four times what one did. That is what eight frames decoded side by side
  in place use as well, but in one process.

## The readings

The pool arm (P) is ADR 4562's B with the pool. The walks were A P, P A, A P in one
`tools/bounded.sh --lock --clock` hold from 09:23, in ADR 4562's form, at a one-minute load of 7
to 68, with figures the walk left unjudged under its load ceiling. `turn` in milliseconds, in run
order, with each arm's median:

| row | A | median | P | median | band |
|---|---|---|---|---|---|
| `22060_A1_01_Plans.pdf` p1 | 136.8, 254.9, 240.0 | 240.0 | 279.5, 811.9, 216.4 | 279.5 | 105.6 – 216.3 |
| `issue12841_reduced.pdf` p1 | 94.7, 136.5, 152.3 | 136.5 | 179.5, 199.7, 181.7 | 181.7 | 78.1 – 152.4 |
| `issue13931.pdf` p1 | 91.6, 153.6, 118.2 | 118.2 | 138.1, 122.7, 135.0 | 135.0 | 57.4 – 125.0 |
| `issue14415.pdf` p1 | 34.0, 38.4, 45.6 | 38.4 | 36.2, 38.1, 40.9 | 38.1 | 26.1 – 41.0 |
| `images.pdf` p1 | 111.1, 132.2, 175.7 | 132.2 | 138.0, 105.0, 120.2 | 120.2 | 91.2 – 160.0 |

**This hold was not a quiet one, and the table says so.** A's own walks left 6, 9 and 9 of 36
figures unjudged under the walk's load ceiling and found 2, 8 and 9 of the rest outside: A missed
`22060`'s band itself in two of three. P's walks judged 36, 33 and 21 figures and found 6, 5
and 5 outside. The gates of this round were started beside P's third walk
once the five rows above had been taken. So the table compares the two arms in the same minutes,
and it is not a reading of either against its band. P's first walk, at A's quietest, read
`22060` at 279.5 against A's 136.8. Its third, beside A's 240.0, read 216.4. The pool narrows the
queue but is not shown to close it.

## Decision

1. **`pdf-model` keeps `decode_in_place`**, and no band moves. P's `22060` median, 279.5 ms, is
   outside its band, and so is its `issue12841` median, 181.7 ms, which the pool cannot help: one
   frame is one request.
2. **The pool is not kept in the tree.** Its one measured purpose was this row, and it missed. The
   shared sandbox also serves JBIG2, JPEG 2000 and CCITT requests, where a pool would start up to
   four workers with no figure that asks for them, and four gigabytes of decode ceiling where one
   was. Parallelism is decided by measurement here, and this measurement says no. The construction
   is above, and round 2541's record names the patch.
3. **What is left is not the crossing of one frame.** ADR 4561's probe has a single
   `issue12841_reduced.pdf` frame crossing in about 37 ms more than in place, but the walk shows
   about 75. The next step is to time the stages inside the walk's own process for that page,
   before anything else is built.
