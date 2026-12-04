# 4504 — `DCTDecode` stays in place after the kept region, and the next steps are named

Session 2530. Status: **accepted**. Context: the owner's `doc/questions/A1727`; ADRs 4323 (the A/B
before this one), 4502 (the crossing measured) and 4503 (the kept region); `CLAUDE.md` principle 2
("A regression fails the gate").

## Context

A1727 orders the work: measure the crossing apart from the decode, remove what it finds, and then
re-run the A/B. `pdf-model` switches off `decode_in_place` only where `issue12841_reduced.pdf` and
`22060_A1_01_Plans.pdf` both stay inside their bands. If `22060` still misses, a small pool of
decoder workers (`Q1609`'s construction 3) comes before any switch.

## The readings

A is main's release build (`98c538fe7`). B is the same tree with ADR 4503's kept region, populated
mappings and parallel copy-out, and `pdf-model` calling `pdf_sandbox::decode`. Each arm walked the
whole of `doc/checks/turn-path.toml` from a cargo profile layout, so the walk judged it. The walks
were alternated A B, B A, A B in one `tools/bounded.sh --lock --clock` hold, from 15:21 to 15:57.
The one-minute load at the walks' starts and ends was between 8 and 30. `turn` in milliseconds,
one figure per walk, in run order:

| row | A | B | band |
|---|---|---|---|
| `22060_A1_01_Plans.pdf` p1 | 145.1, 143.3, 141.8 | 393.2, 405.2, 363.6 | 105.6 – 216.3 |
| `issue12841_reduced.pdf` p1 | 107.9, 90.4, 90.9 | 169.6, 187.2, 170.5 | 78.1 – 152.4 |
| `issue13931.pdf` p1 | 103.8, 71.8, 70.4 | 128.6, 130.7, 144.2 | 57.4 – 125.0 |
| `issue14415.pdf` p1 | 32.5, 34.7, 31.5 | 36.7, 36.9, 39.4 | 26.1 – 41.0 |
| `images.pdf` p1 | 113.3, 116.0, 111.0 | 103.3, 101.0, 108.8 | 91.2 – 160.0 |

A's walks found 0, 3 and 0 of 36 figures outside their bands. The 3 were `personwithdog.pdf`'s, in
A's second walk only. B's found 6, 6 and 7: the turn and the seventh of `22060`, `issue12841` and
`issue13931`, and in the third walk `issue14415`'s seventh. Against ADR 4323's B, the medians fell
from 453.6 to 393.2 ms on `22060` and from 191.0 to 170.5 ms on `issue12841`. The kept region paid
for 20 to 60 ms of the gap.

## Decision

1. **`pdf-model` keeps `decode_in_place`.** Both named rows still miss, and so does `issue13931`.
   `zune-jpeg`'s row stays in the document process's group.
2. **The kept region stays** (ADR 4503). It is correct, tested, and cheaper on every frame.
3. **What comes next, in A1727's order:**
   - The worker decodes the bands straight into the region. That removes the 32 ms copy into it
     that ADR 4502 measured, and the fresh `Vec`'s faults behind it.
   - `22060` misses by 150 to 190 ms, which no crossing figure explains. Its eight frames queue
     through one worker, while in place they decode side by side. That is the pool's case
     (`Q1609` construction 3). A1727 builds it only once the first removal is measured, and the
     A/B is then taken again.

## Consequences

`walks_on_own_threads`' witness keeps its subject. `issue12841`'s gap is now about 80 ms, of which
ADR 4502 accounts for about 74 in the probe. The direct decode would take that to about 40, inside
the band's upper edge in the walk, if the probe's figures carry over.
