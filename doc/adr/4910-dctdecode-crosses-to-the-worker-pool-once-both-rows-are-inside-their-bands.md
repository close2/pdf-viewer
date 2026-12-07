# 4910 — `DCTDecode` crosses to the worker pool, once both rows are inside their bands

Session 2588. Status: **accepted**. Context: the owner's `doc/questions/A1727` ("re-run the A/B before
switching `pdf-model` off `decode_in_place`"; its reading: "Keep the in-place route until both rows
fit inside their bands"); `doc/questions/A1129` (option 2: the
decoder belongs in the confined worker); ADR 4676 (`issue12841` inside through one worker, `22060`
not); ADR 4909 (the pool).

## The A/B

ADR 4676's instrument, as ADR 4909 states it: the turn walk's own child, the walk's environment,
32 threads, five rounds, the quickest round's figure, the route and the pool's size chosen by an
environment variable in a copy of the tree. In place (P) against the pool of eight (W8), alternated
P W8 W8 P four times over twelve children for each row, in one `tools/bounded.sh --lock --clock`
hold from 12:44 on 2026-12-07 at a one-minute load of 30 to 34. Milliseconds, in run order:

| row | arm | `turn` | median | `seventh` median | band (`turn`; `seventh`) |
|---|---|---|---|---|---|
| `22060_A1_01_Plans.pdf` p1 | P | 126.2, 141.9, 155.4, 180.6, 148.7, 176.9 | 152.0 | 145.3 | 105.6 – 216.3; 110.5 – 216.2 |
| | W8 | 196.0, 179.1, 186.6, 198.4, 191.2, 202.0 | 193.6 | 196.3 | |
| `issue12841_reduced.pdf` p1 | P | 106.9, 103.3, 95.4, 103.9, 119.1, 99.5 | 103.6 | 101.9 | 78.1 – 152.4; 77.6 – 152.9 |
| | W8 | 144.4, 110.8, 129.0, 127.6, 153.2, 126.5 | 128.3 | 132.9 | |

Every `22060` child through the pool is inside its `turn` band, the slowest at 202.0, and every
`seventh` too, the slowest at 213.2. Of `issue12841`'s six, five are inside and one is 0.8 ms past
the ceiling; the median is 24 ms inside. ADR 4909's first hold agrees: W8 read medians of 180.7 and
139.8 against P's 155.0 and 96.8. The pool costs `22060` about 42 ms and `issue12841` about 25 against
in place. That is the price of the confinement the owner chose, and both rows still fit.

`issue12841`'s one frame is past the ordinary worker's ceiling, so it goes to a `Sandbox::whole`
worker of its own and never through the pool (ADR 4283). Its figure moved from ADR 4676's 138.8 to
128.3 here at a similar load; the pool did not change its route.

## The walks with the route on

`tools/state.sh launch` on the switched tree judged 49 figures: every clock inside, and two counted
`frame_kinstructions` floors below their bands, because callgrind does not follow the worker. ADR 4911
reads them function by function and re-takes them.

`tools/state.sh turn` judged 36 figures twice. Every row with a `DCTDecode` photograph was inside
both times. In the second walk, from 14:36 at a one-minute load of about 20: `22060` `turn` 176.2 and
`seventh` 173.3, `issue12841` 108.8 and 107.9, `issue13931` 89.1 and 89.2, `images.pdf` 131.8 and
131.6. Three figures were outside:

| row | first walk | second walk | band |
|---|---|---|---|
| `issue14415.pdf` p1 `turn` | inside | 41.54 | 26.1 – 41.0 |
| `issue14415.pdf` p1 `seventh` | 37.99 | 39.69 | 24.6 – 37.9 |
| `issue19802.pdf` p1 `seventh` | inside | 24.19 | 12.9 – 20.1 |

`issue19802.pdf` has no image, so the route cannot move it. `issue14415.pdf` p1 has one `DCTDecode`
image, 1174 lines high. Its crossing might be what cost it the 0.1 to 1.8 ms it missed by.

## The A/B of the two rows that missed

The same instrument, at `nice` 0. A first attempt at the walk's `nice` 19 was starved at a load of
190, with one child taking four minutes, and was stopped. Main's own binaries (`73aeaf10e`, built
for this A/B) were a third arm, M. Two holds at a one-minute load of 64 to 75, from 15:39 and 15:41
on 2026-12-07, arms alternated. Medians of `turn` and `seventh` in milliseconds, six children an arm
in each hold:

| row | hold | P (this tree, in place) | W8 (this tree, the pool) | M (main) |
|---|---|---|---|---|
| `issue14415.pdf` p1 | 15:39 | 49.9; 45.4 | 43.8; 42.7 | — |
| | 15:41 | 45.6; 49.3 | 50.3; 49.3 | 43.6; 41.2 |
| `issue19802.pdf` p1 | 15:41 | — | 25.7; 26.9 | 24.6; 24.9 |

Every arm is past both rows' ceilings at this load, so these holds compare the arms. They are not a
reading of any arm against its band. Over the twelve children of P and of W8, `issue14415`'s
`turn` medians are 47.6 and 47.2, and its `seventh` medians 47.4 and 47.6. The interpretation
stage, which holds the decode, read 13.2 and 13.9 in place against 13.1 and 15.9 through the pool.
Between the two holds the difference changes sign, and it is smaller than the spread inside either
arm. **The pool does not measurably lose `issue14415`.** `issue19802`'s two arms agree to 1.1 and 2.0
ms, with no image to decode, so its miss is the machine's load. Main read `issue14415` a little
quicker than this tree in place, where the pool is not used. That difference is the unmerged stack
beneath this round, not this change.

Both walks were then run again on this tree. `state.sh turn` passed with 12 of 36 figures judged,
and a second turn walk, run with all of its output, passed with 3 judged at loads of 27 to 117. Both
times the rest were left unjudged under the walk's load ceiling. `state.sh launch` passed with all 49
figures inside, and the two re-taken `frame_kinstructions` bands held (ADR 4911).

## Decision

1. **`pdf-model` decodes `DCTDecode` through `pdf_sandbox::decode`**, so the confined worker pool
   answers it, as A1129 chose and A1727 allowed once both rows fit. No clock band moved. The two
   rows the turn walk found outside are not this switch's: the A/B above finds no difference on
   `issue14415`, and `issue19802` decodes nothing.
2. **`pdf_sandbox::jpeg::decode_in_place` stays** as a public function of the same decode. Its
   one caller outside `pdf-sandbox` was this one; it is what a future measurement compares against.
3. **What the pool still costs**, in order of size: on `22060`, the eight crossings' copy out and the
   destination faults (ADR 4676), beside each other now rather than queued; on `issue12841`, the one
   frame's crossing, about 25 ms. ADR 4676 decision 3 lists the stages left to take out.
