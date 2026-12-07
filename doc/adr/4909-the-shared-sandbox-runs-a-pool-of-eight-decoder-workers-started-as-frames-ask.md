# 4909 — The shared sandbox runs a pool of eight decoder workers, started as frames ask for them

Session 2588. Status: **accepted**. Context: the owner's `doc/questions/A1727` ("then build a small
decoder-worker pool (`Q1609` construction 3) only if `22060_A1_01_Plans.pdf` still misses its
band"); `doc/questions/Q1609`; ADR 4563 (a pool of four, measured before ADRs 4673 to 4675 and not
kept); ADR 4676 (after those three, `22060` still read about 379 ms through one worker against a band
ending at 216.3, its frames queueing); `CLAUDE.md` principle 2 ("Nothing eager").

## The construction

ADR 4563's, built again. `Sandbox` holds its idle workers and a count of the live ones behind one
mutex, with a condition variable. A request takes an idle worker. Where there is none and fewer than
the pool's size are alive, it starts one outside the lock, so that a request that finds an idle
worker never waits for another's start. Otherwise it waits for one to be handed back. A worker that
fails a request is dropped and counted out, its region with it (ADR 4503). The shared sandbox's size
is `min(POOL, the caller's rayon threads)`. A sandbox made for a budget of its own
(`Sandbox::with_timeout`, `Sandbox::whole`) keeps one worker, as before. Each worker is started and
confined exactly as the single worker was: the same program, filter, Landlock ruleset, address-space
ceiling, thread count and kept region. The unit test `a_pool_starts_a_worker_only_when_every_live_one_is_busy`
holds that one request at a time starts one worker, and that a second starts only while the first is
busy.

## The size, derived

**From what a page decodes at once.** `pdf-model` decodes a page's images ahead of their `Do`
(ADR 1321), as many at once as `AHEAD_BUDGET`'s 128 MiB of rasters admits, and an image's soft mask
is decoded beside it (ADR 1481). `22060_A1_01_Plans.pdf` p1 has four 2480 × 2630 photographs of
26.1 MB each, every one with a 2480 × 2630 `DCTDecode` mask, and six small frames besides. The budget
admits the four at once, so eight large frames decode side by side in place. ADR 4563's four workers
queued them two deep. Eight lets them run as they do in place, and the hold below measured eight
against four.

**And bounded by memory.** An idle worker holds about 3 MB resident (ADR 4563). A worker keeps one
region of up to `region::KEPT` (128 MiB), sized to the largest frame it has answered. Eight workers
are therefore at most a gigabyte of kept regions in the worst case, and on the witness they hold what
its eight frames hold: a child of the turn walk for `22060` p1 through the pool ran eight workers
whose resident sets summed to 214 MiB at their peak (219 032 kB, sampled every 200 ms). That is what
the same eight frames cost decoded side by side in place, where they are allocations of the parent.
A ninth worker would start only for a ninth frame decoding at once, which no page's ahead budget asks
for at that size. Each worker is a process with its own gigabyte of address-space ceiling, so a
larger pool would raise the ceiling on what a hostile page can make the machine hold without serving
any page this tree measures.

**Nothing at launch.** No worker starts before a request, and a second starts only for a request
that finds every live one busy. A document whose images decode one at a time starts one worker. A
page of eight large frames starts eight on its first turn and keeps them for the process, so a later
turn pays no start. ADR 4563 measured a start at 2.6 to 5.0 ms on a quiet machine.

## The readings

In ADR 4676's instrument: the turn walk's own child `turn_probe`, run by hand with the walk's
environment (unpinned, `RAYON_NUM_THREADS` removed, so 32 threads, five rounds, the quickest round's
`turn`), in a copy of the tree in which an environment variable chose `pdf-model`'s route and the
pool's size. Arms were alternated child by child in one `tools/bounded.sh --lock --clock` hold, from
12:41 on 2026-12-07 at a one-minute load of 25 to 31. `22060_A1_01_Plans.pdf` p1, `turn` in
milliseconds in run order:

| arm | turn | median | `seventh` median |
|---|---|---|---|
| in place | 148.2, 204.6, 155.0 | 155.0 | 170.0 |
| pool of 8 | 169.3, 275.6, 180.7 | 180.7 | 191.4 |
| pool of 4 | 205.9, 220.6, 206.3 | 206.3 | 235.8 |
| one worker | 532.7, 438.5, 391.8 | 438.5 | 438.8 |

The band is 105.6 to 216.3 for `turn` and 110.5 to 216.2 for `seventh`. Four workers bring `turn`
inside but leave `seventh` outside. Eight bring both inside. One worker is ADR 4676's queue, as
before. ADR 4910 has the A/B that decides the switch.

## Decision

1. **The shared sandbox runs a pool of up to eight workers** (`POOL` in `pdf-sandbox`), started
   lazily, each confined as the one worker was.
2. **JBIG2, JPEG 2000 and CCITT requests share the pool.** ADR 4563 did not keep its pool partly
   because those requests would start workers with no figure that asks for them. They still start a
   worker only when every live one is busy, so a page that decodes one such image at a time starts
   one, and a page that decodes several beside each other is the case the pool exists for.
