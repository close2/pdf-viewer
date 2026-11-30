# 4120 — XFA's read stays off the launch path until a page one reads it

Session 2421. Status: **accepted**. Closes ADR 4099's open question (section 4, "whether it still
does is the wiring round's to read"). Supersedes nothing: ADR 3918's plan, a read on a worker
thread beside the bring-up, stays the plan for the round that builds a generated page one.
Context: `CLAUDE.md` principle 2 ("Nothing eager"); ADRs 3918, 4099, 4107, 4119; `doc/todo/78`
sections 2 and 6.

## The decision

**Nothing on the launch path reads a form's XFA, and no thread is started for it.** Two reasons
hold, and either one is enough.

1. **Nothing would read what it returns.** The layout that turns a Form DOM into a page is not
   built (`doc/todo/78` section 5), so page one of a `/NeedsRendering` document is the page its
   producer wrote, and that page needs nothing of the merge. A read started at the open would be
   work page one does not need, done before page one. Principle 2's first rule forbids exactly
   that. It would cost 6 to 16 MiB of anonymous memory against page one's 2 to 3 (ADR 4119),
   and the reader would get nothing from it.
2. **On the worst form held, it does not fit beside the bring-up.** On the gate's own children
   `xfa_dhl_shipment`'s read ended after page one's join in 10 of 18 cold children (ADR 4119). So
   on that form a generated page one would wait for the read, by a median of 27 ms where it
   waited at all. It fits on the other three forms, ending 33 to 52 ms before the device at the
   median.

## What wires it

The round that builds a generated page one wires the read, because that round is the first in
which page one needs it. It starts the read at the open of a document whose `/NeedsRendering` is
true, on a thread beside the bring-up, as ADR 3918 drew. It shares the open's `Document`, not a
second one. It runs the gate with `PDFVIEWER_LAUNCH_XFA_READ`'s milestones turned into the wired
read's own, and it says what page one waits for on dhl against `bring_up_ms`'s band. The lever
for that wait is the read's tokenizer and Flate decode, which are 67 % of dhl's read (ADR 4107).
A document without the flag reads no packet, as now.
