# Q1203: May the viewer interpret the next page while it is idle?

Asked by round 2327 (review 2327, finding 2327-H04). This blocks nothing. Until it is answered,
the viewer interprets a page only when the page arrives on the screen, as it does today.

## The situation

A page turn pays its interpretation after the key is pressed. `doc/performance.md` section 3e puts
that at 1.5 ms on a text page and at 17 to 35 ms on photograph pages, most of a turn. The only page
read ahead is page one at launch (ADR 1531). An off-screen page's display list is dropped the moment
it leaves the screen, so a turn back interprets again too. `CLAUDE.md` principle 2 says that
latency matters more than throughput. Its "Nothing eager" rule governs startup, and your answer of
2026-10-12 objected to work done only to cover a wait that happens anyway. Interpreting page N+1
while the reader looks at page N is speculative work of that kind: it is wasted whenever the reader
jumps elsewhere or closes the document.

## The options

1. **Read the next page ahead in idle time.** Start only after the current page's frame has been
   presented. Run on a thread of its own. Cancel when any command arrives. Keep the result within
   the display-list memory the arrangement already allows. Keep the page just left as well, so that
   a turn back is free. Measure the forward turn and the turn back in the launch gate.
2. **Keep only the page just left**, and read nothing ahead. A turn back is free and nothing is
   speculative.
3. Keep things as they are, and record the decision in an ADR.

## Recommendation

Option 1, gated on the per-document caches of review 2327's G1 being built first. Those caches
make much of the read-ahead's saving available to every turn without speculation, and the
read-ahead should be priced against what is left after them.
