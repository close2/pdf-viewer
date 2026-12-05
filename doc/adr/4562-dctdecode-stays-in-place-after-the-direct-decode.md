# 4562 — `DCTDecode` stays in place after the decode into the region, and the pool is owed

Session 2541. Status: **accepted**. Context: the owner's `doc/questions/A1727`; ADRs 4504 (the A/B
before this one, whose form this repeats) and 4561 (the decode into the region).

## Context

A1727 switches `pdf-model` off `decode_in_place` only once `issue12841_reduced.pdf` and
`22060_A1_01_Plans.pdf` stay inside their bands, and ADR 4504 added `issue13931.pdf`, which missed
with them. ADR 4561 removed the copy into the region. This is the A/B taken after it.

## The readings

A is HEAD's release build (`585cc526d`). B is the same tree with ADR 4561 and `pdf-model` calling
`pdf_sandbox::decode` for a `DCTDecode` frame. Each arm walked the whole of
`doc/checks/turn-path.toml` from a cargo profile layout, built with `RUSTC_WRAPPER=` empty. The
walks were alternated A B, B A, A B in one `tools/bounded.sh --lock --clock` hold, from 08:33 to
09:15, behind ADR 4561's probe in the same hold. The one-minute load at the walks' starts and ends
was between 10 and 26. `turn` in milliseconds, in run order, with each arm's median:

| row | A | median | B | median | band |
|---|---|---|---|---|---|
| `22060_A1_01_Plans.pdf` p1 | 135.8, 166.1, 138.3 | 138.3 | 431.3, 440.5, 394.9 | 431.3 | 105.6 – 216.3 |
| `issue12841_reduced.pdf` p1 | 100.3, 94.5, 88.2 | 94.5 | 175.8, 169.0, 142.7 | 169.0 | 78.1 – 152.4 |
| `issue13931.pdf` p1 | 73.3, 71.7, 70.7 | 71.7 | 123.4, 131.9, 108.6 | 123.4 | 57.4 – 125.0 |
| `issue14415.pdf` p1 | 34.4, 32.3, 35.7 | 34.4 | 37.4, 37.7, 33.9 | 37.4 | 26.1 – 41.0 |
| `images.pdf` p1 | 108.7, 103.0, 109.0 | 108.7 | 130.7, 121.8, 98.7 | 121.8 | 91.2 – 160.0 |

A's walks found 0, 0 and 0 of 36 figures outside their bands. B's found 4, 6 and 2: the turn and
the seventh of `22060` in all three, of `issue12841` in the first two, and of `issue13931` in the
second. Against ADR 4504's B, `issue12841`'s median fell from 170.5 to 169.0 ms and its third walk
came inside the band at 142.7. `22060`'s did not move (393.2 then, 431.3 now, under a heavier load).

## Decision

1. **`pdf-model` keeps `decode_in_place`.** `22060` misses by more than 200 ms in every walk, and
   `issue12841` in two of three.
2. **ADR 4561's decode into the region stays.** It removes a copy on every direct frame and the
   worker's own raster beside the region.
3. **The pool is owed**, because `22060` still misses (A1727). Its frames queue through one worker
   while in place they decode beside each other, and no crossing figure accounts for a 290 ms gap:
   ADR 4561's probe has a single `22060` frame crossing in 63 ms against 45 in place. ADR 4563 has
   the pool, its cost and its A/B.
