# 4676 — The DCT crossing is timed inside the turn walk, and `DCTDecode` stays in place

Session 2555. Status: **accepted**. Context: the owner's `doc/questions/A1727` ("measure the worker
crossing cost apart from the decode … keep the in-place route until both rows fit inside their
bands"); ADR 4563, decision 3 (one frame crossed about 37 ms slower than in place in ADR 4561's probe,
but about 75 in the walk); ADRs 4673 to 4675 (what this measurement removed).

## The instrument

The probe ran in a copy of the tree, never this worktree. Every stage of both routes wrote a
microsecond stamp of the realtime clock to standard error, in the parent and in the worker, so that
the two sides line up. An environment variable sent `pdf-model`'s `DCTDecode` frames to
`pdf_sandbox::decode` in place of `decode_in_place`. The process was the turn walk's own child,
`turn_path`'s `turn_probe`, run by hand for `issue12841_reduced.pdf` p1 with the walk's environment.
On this machine that means unpinned, `RAYON_NUM_THREADS` removed and so 32 threads, five rounds, and
the walk's figure (the quickest round's `turn`). Its standard error went through a pipe, because the
worker's `RLIMIT_FSIZE` kills it on a file. Arms were alternated child by child in one
`tools/bounded.sh --lock --clock` hold each: P in place; WA the worker route at HEAD; WB with ADRs
4673 and 4674; WC with ADR 4675 as well. Medians over 15 frames (three children of five rounds), in
milliseconds, from the hold of 22:50 at a one-minute load of 28 to 36:

| stage | P | WA | WB | WC |
|---|---|---|---|---|
| request built | — | 1.2 | 1.4 | 1.4 |
| request sent and read by the worker | — | 5.6 | 5.4 | 5.5 |
| destination faulted, beside the decode (ADR 4673) | — | — | 27.4 | 32.9 |
| the worker maps the region | — | 8.2 | 7.5 | 0.00 |
| decode | 63.2 | 67.2 | 66.8 | 69.1 |
| answer, unmap, descriptor back, write | — | 5.2 | 5.0 | 0.06 |
| the parent maps the region | — | 7.7 | 0.00 | 0.00 |
| copy out | — | 49.3 | 13.8 | 14.4 |
| the whole call | 63.2 | 150.8 | 104.1 | 100.4 |
| the child's `turn`, three children | 102.0 | 176.7 | 145.4 | 138.8 |
| `samples_of_frame`; the turn's `transfer` | 0.01; 7.7 | 0.01; 7.0 | 0.01; 7.3 | 0.01; 7.4 |

The handoff to the image (`samples_of_frame`) and the upload (`transfer`) do not depend on the route.
Two earlier holds agree in direction. At 22:17, at a load of 54 to 73, P against WA read a call of
121.2 against 223.1 and a turn of 172.0 against 261.9, with the copy out at 52.6. At 22:38, at 52 to
60, P, WA and WB read calls of 67.7, 166.3 and 138.0 and turns of 116.5, 216.2 and 172.8.

## Why 37 in the probe and 75 in the walk

ADR 4561's probe was a `pdf-sandbox` example process of its own at four threads. It read 78.3 ms in
place and 115.4 through the worker, a gap of 37.1. In the walk's child the same frame's gap was 87.6
in the call (63.2 against 150.8) and 74.7 in the turn. The extra 50 ms comes from both sides:

- **In place is quicker inside the walk's process**, by 15.1 ms in the hold above (63.2 against
  78.3) and by 33 in a quieter one (below). This round did not find out why the example process
  decodes the same frame more slowly in place. It is a property of the probe and not of the crossing.
- **The worker side is slower in the walk's process under load**, by 35.4 ms in the hold above, and
  33.1 of that is the copy out with its mapping (57.0 against the probe's 23.9). The copy took every
  fault of a fresh eighty-megabyte destination, on as many threads as the process has.

A fourth hold, at 23:51 with a one-minute load of 16 to 54, ran HEAD's two routes at the walk's 32
threads and at the probe's four (`RAYON_NUM_THREADS=4`, which also gives the worker four), alternated
over twelve children. In place read 45.5 at 32 threads and 44.9 at four. Through the worker the copy
out read 31.5 at 32 threads and 20.5 at four, so faults taken on 32 threads at once cost more than on
four. The worker's decode read 52.9 against 75.5. The gap in the call was 72 and 83, so at this load
the four threads alone did not reproduce the probe's 37. The probe's in-place figure did that.

So the 75 is the probe's 37 plus two things the probe did not have: an in-place decode 15 to 33 ms
quicker, and a copy out that took the destination's faults and cost 8 to 33 ms more. ADR 4673 takes
the faults out of the copy. That is why the walk's own figure matters here and the probe's does not.

## Decision

1. **`pdf-model` keeps `decode_in_place`**, and no band moves. In the hold above, the worker route
   with all three removals put `issue12841_reduced.pdf` p1 inside its band (138.8 ms against 78.1 to
   152.4), but 37 ms behind in place. Straight after, in the same hold, `22060_A1_01_Plans.pdf` p1
   read 152.5, 151.5 and 160.2 in place against 375.5, 379.3 and 391.8 through the worker, and its
   band ends at 216.3. Its fourteen frames queue through one worker while in place they decode beside
   each other, and ADR 4563's pool did not bring them in either. A1727 switches only once both rows
   fit, so the whole-file A/B against main that a switch would need was not taken: one of its two
   rows misses by 160 ms in every child.
2. **ADRs 4673 to 4675 are kept.** Each moved the stage it targets: copy out 49.3 → 13.8, the
   parent's mapping 7.7 → 0, the worker's mapping and unmapping 13.4 → 0.1. They serve every
   confined DCT frame. That means `print-job` today, and `pdf-model`'s route when it moves.
3. **What is left of the crossing**, in order of size: the copy out (about 14 ms, the one copy ADR
   4561 keeps); the faults of the destination, now beside the decode but still the machine's work;
   the codestream written through the socket (about 5.5 ms for 5.85 MB, which a region for the
   request would remove); and building the request (1.4 ms, a copy of the codestream into one
   buffer, which a vectored write would remove). None of these explains `22060`. That row is
   decided by frames queueing, which is the pool's question (ADR 4563) and not the crossing's.
