# 4675 — A worker keeps its mapping of the kept region, and the parent names it rather than sending it

Session 2555. Status: **accepted**, built. Context: the owner's `doc/questions/A1727` ("reusable
pre-faulted `memfd`"); ADRs 4304 (the region and its descriptor), 4503 (the kept region), 4674 (the
parent's half of the same step); ADR 4676 (the stages timed in the walk).

## Context

The worker mapped each request's region with `MAP_POPULATE`, wrote the raster, unmapped it, and gave
its descriptor back. For a kept region this happened again on every frame. Inside the turn walk's
child, mapping cost 8.2 ms and unmapping 5.2 ms of `issue12841_reduced.pdf`'s crossing (ADR 4676).

## Decision

1. **Two request flags say how the region travels** (`protocol::Passed`). `FLAG_KEEP_REGION`: the
   descriptor travels, and the worker keeps its mapping after answering. `FLAG_HELD_REGION`: no
   descriptor travels, and the request names the mapping the worker kept. With neither flag the
   descriptor travels and is unmapped after the answer, as before.
2. **The parent sends a kept region to be kept, and names it after that** while the length it asks
   for is the length the worker mapped. The parent records that length on the `Region`
   (`Region::held`). A frame asking for a different length sends the region again, to be kept at the
   new length. A region past `region::KEPT` is sent plainly, because it is dropped after one answer.
3. **The worker holds at most one mapping.** A region whose descriptor arrives replaces the mapping
   it holds, since by then the parent has dropped the region that mapping was of. A named region
   answers only from a held mapping of exactly the stated length, so no answer is written past what
   the request allowed. A request naming a region the worker does not hold is refused in a sentence,
   and the parent then replaces the worker, as it does for any refused exchange. The descriptor is
   still given back before every answer.

**What a held mapping lets a worker do that it could not do before**: write into the region between
its own answers. ADR 4503 already let the parent read the region without a write seal, on the
argument that a worker writing during the copy can change only which of its own answer's bytes
arrive. A worker writing between answers changes nothing the parent has already read: the parent
copies out once and never forms a reference into the region (ADRs 4561, 4674). The confinement does
not change either. The worker makes no new system call, because the held mapping is one it was
given and `munmap` is only deferred.

## The readings

In one hold beside ADR 4673's two arms, 15 frames, medians in ms: the worker's mapping went from
7.5 to 0.00, and answering plus unmapping from 5.0 to 0.06. The whole call moved from 104.1 to
100.4, and the child's turn figure from 145.4 to 138.8. Those two are within the hold's spread. The
two stages this targets went to zero.

## Consequences

- The worker's address space holds up to `region::KEPT` mapped between requests. A DCT request
  had that mapping during its decode already, so its worst case is unchanged. A JBIG2, JPEG 2000 or
  CCITT request answered by a worker that holds a mapping is new: it decodes with up to 128 MiB less
  of the ordinary worker's 1 GiB ceiling. A decode that needs that last eighth is refused by the
  ceiling, in a sentence, as before, and the worker that replaces it holds nothing.
- `tests/jpeg_decode.rs` decodes frames of two sizes through one worker of its own in the order
  first, first, second, first, first, so a region is sent, named, sent again at another length, and
  named again. Every answer matches the frame decoded in place.
