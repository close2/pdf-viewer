# 4323 — `DCTDecode` stays in place: the worker's route misses with row bands too

Session 2494. Status: **accepted**. Context: the owner's `doc/questions/A1614`; ADRs 4283 and 4306
(the in-place route), 4303 and 4304 (threads and the region), 4321 (row bands in the worker), 1969
(an A/B in one hold); `CLAUDE.md` principle 2 ("A regression fails the gate").

## Context

A1614 owes row bands in the worker, then an A/B. If `issue12841_reduced.pdf` and
`22060_A1_01_Plans.pdf` stay inside their bands, `pdf-model` switches to `pdf_sandbox::decode` and
`zune-jpeg` moves to the confined group. If `22060` still misses, the next step is a small pool of
decoder workers (`Q1609`'s construction 3).

## The readings

A is main's release build (`0c9cbbff5`). B is this tree's, with `pdf-model` calling
`pdf_sandbox::decode` and the worker cutting every frame at its rows. Each arm walked the whole of
`doc/checks/turn-path.toml` in a cargo profile layout, so the walk judged it. The walks were
alternated A B, B A, A B in one `tools/bounded.sh --lock --clock` hold that began at 04:38. The load
over one minute was between 13 and 29 at the walks' starts and ends. It passed the walk's ceiling
of 32 during A's second and third walks, which judged 33 figures each. The table gives `turn` in
milliseconds, one figure per walk, in run order:

| row | A | B | band |
|---|---|---|---|
| `22060_A1_01_Plans.pdf` p1 | 128.9, 135.7, 141.9 | 460.3, 453.6, 437.3 | 105.6 – 216.3 |
| `issue12841_reduced.pdf` p1 | 92.4, 94.7, 94.6 | 174.3, 192.9, 191.0 | 78.1 – 152.4 |
| `issue13931.pdf` p1 | 71.0, 69.5, 74.5 | 147.2, 145.3, 133.1 | 57.4 – 125.0 |
| `issue14415.pdf` p1 | 32.5, 35.7, 32.0 | 41.2, 41.9, 40.0 | 26.1 – 41.0 |
| `images.pdf` p1 | 106.1, 105.0, 99.2 | 110.2, 104.3, 108.6 | 91.2 – 160.0 |

B's walks judged 36 figures each and found 8, 8 and 7 outside their bands. A's found none. No
other row moved past its noise. Against round 2465's B, which had no row bands, the medians went
from 523.0 to 453.6 ms on `22060` and from 195.1 to 191.0 ms on `issue12841`. The bands at rows paid for
little of the gap.

## Decision

1. **`pdf-model` keeps `decode_in_place`.** Both named rows miss, and so do two more. `zune-jpeg`'s
   row stays in the document process's group.
2. **Row bands in the worker stay** (ADR 4321). They are correct, tested, and the cheaper half of
   whatever route is taken next.
3. **The pool is not built yet.** It answers `22060`'s eight frames queuing through one worker. It
   does not answer `issue12841`, which is one frame already in bands on the worker's threads, and
   pays for the crossing itself. `doc/questions/Q1727` asks to measure that cost apart and remove
   it first, by timing one frame in place against the worker, outside the turn walk.

## Consequences

`walks_on_own_threads`' witness keeps its subject. The in-place decode still waits inside the pool.
