# Q1743 — May a read the window's own process makes stop itself under a work allowance?

Source: review 2498, entry `2498-R12` (fifteen findings of reviews 2491, 2493, 2496 and 2497);
CLAUDE.md principle 3; ADRs 1809, 0241 and 0657; finding 2307-S01.
Status: **open**. It is answered when
`A1743-may-a-host-side-read-stop-itself-under-a-work-allowance.md` exists beside this file.

## Why it needs the owner

ADR 1809 records the owner's ruling that a page is not refused by a count of operators, because
"time is the person's to stop". The mechanism it names is the confined worker, which is killed when
the person asks. Fifteen of the hostile-input findings run outside that worker, in the window's own
process: the optional-content /Order read at open, the layer panel, an FDF import, the form field
table on every frame, popups, a structure destination at open, the accessibility walk and Tab,
`Pages` per page, outline titles, the outline's section on every turn, and the in-place DCT route.
A two-object file hangs the window there, and no stop exists to press.

Bounding those reads by a work allowance (a count of objects entered, of bytes decoded) is a count,
and ADR 1809 retired counts. The review reads the ruling as being about the interpreter in the
worker, where a person can stop it. A count that stands in for a missing stop is a different thing,
and only the owner can say whether the ruling covers it.

## Options

1. **A work allowance on every host-side read.** Each read takes an allowance sized far above any
   real document (for example 2^20 objects entered, and the decoded-text bytes the caller can
   show). Past it the read stops with a typed cut, and the window says so. ADR 1809 stays as it is
   for the worker.
2. **Move these reads into a worker.** This is 2307-S01's direction. Each read gets ADR 1809's stop
   and no count. It is a larger change, it adds a round trip to the open, the layers panel, the
   field table and the turn, and those are latency the owner ranks first.
3. **A stoppable host task.** Each read runs on a thread the window can abandon, with progress
   shown. Nothing is counted, but an abandoned thread keeps its memory until it returns, and the
   hostile shapes are memory as well as time.

## Recommendation

Option 1 now, and option 2 as 2307-S01's longer road. The allowance is what the host has instead of
a stop. A document that reaches it is reported by name, never refused silently.

Meanwhile the tree keeps today's behaviour, and the fifteen findings stay open.
