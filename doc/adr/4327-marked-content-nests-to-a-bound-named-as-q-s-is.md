# 4327 — Marked content nests to a bound named as `q`'s is

Session 2502. Status: **accepted**. Context: review 2491 finding Q08, ADR 0271 (`MAX_STATE_DEPTH`),
ADR 1809. The charge for open sections is C4's (review 2498) and is not this decision.

**The decision.** `MAX_MARKED_DEPTH` is 256, the figure `MAX_STATE_DEPTH` stands on and for the same
reason: §C.2's Table C.1 leaves nesting to the processor. A `BMC` or `BDC` past it still opens a
section, so that its `EMC` closes it and not an outer one. A `BDC` past it still asks §8.11.3.2's
optional content of its property list, because that decides what is drawn. Nothing else is read
from the list: §14.9's text, the artifact, the associated files and the `/MCID`. The page reports
`LimitReached { limit: "MAX_MARKED_DEPTH" }`. 4096 open sections naming a mebibyte of
`/ActualText` held four gibibytes, and now hold at most 256 copies.
