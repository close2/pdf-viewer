# 4673 — A DCT raster's destination is faulted in while the worker decodes

Session 2555. Status: **accepted**, built. Context: the owner's `doc/questions/A1727` ("eliminate
the measured crossing overhead"); ADR 4561 (the parent's one copy stays); ADR 4676 (the stages
timed inside the turn walk's own process, which found this one).

## Context

The parent copies a `DCTDecode` raster out of the region into a fresh allocation, the image's own
samples (ADR 4561, decision 2). A fresh allocation's pages are each faulted in by the first write,
so the copy took every fault of eighty megabytes as well as the copy. Inside the turn walk's child,
at the walk's 32 threads, that copy was the largest stage of the crossing: 49.3 ms of
`issue12841_reduced.pdf`'s 150.8 (ADR 4676). ADR 4561's probe, a process of its own at four
threads, read it as 24.

## Decision

The parent allocates the destination as soon as the request is sent, and writes one byte of each
4 096 bytes of it (`region::faulted`), while the worker decodes. The thread doing this would
otherwise be blocked on the worker's answer. `Region::take` then copies into that memory and only
copies. The written value goes through `std::hint::black_box`, because the allocation is known to
be zeroed and a store of zero the compiler can prove redundant would be removed along with its
fault. A destination longer than the answer is cut to it. Where the answer comes back on the pipe,
the destination is dropped unused.

## The readings

The same build of the turn walk's binary with and without this change and ADR 4674, both run as the
walk runs its child for `issue12841_reduced.pdf` p1, alternated in one `tools/bounded.sh --lock
--clock` hold (ADR 4676 has the method). Medians over 15 frames of three children an arm, ms:

| stage | before | after |
|---|---|---|
| destination faulted, beside the decode | — | 27.4 |
| copy out | 49.3 | 13.8 |
| decode in the worker | 67.2 | 66.8 |
| the whole call | 150.8 | 104.1 |

A second hold at a load of 52 to 60 read the copy out at 48.8 before and 16.1 after. The faults are
not free. They run beside the decode on one more thread of the machine, and the worker's decode did
not slow measurably for it. They come off the critical path because the decode takes longer than
they do.

## Consequences

- The parent holds the destination from the request on instead of from the answer on. That is the
  same allocation for the same frame, only earlier, so the peak does not change while a frame
  decodes.
- A refused frame wastes its faulted destination. A refusal is rare, and its cost is the same
  faults the copy would have taken.
