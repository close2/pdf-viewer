# ADR 5455 — `22060`'s turn separates main from no commit at a quiet hour

Status: accepted, 2026-12-09. Session 2656, a measure round.
Context: ADR 5269 (the misses separate no commit; a quiet walk owed), ADR 5421 (`issue14415`, the
same method), record 2652 (`22060` `turn` 224.57 against a band to 216.30, its `step` inside).

## The A/B

Main `d665de280` (M) against `4f2354c46` (F) — `f03306067` before the history was rewritten, the
last commit whose walk held `22060` (ADR 5269), 62 commits behind main. Arms from `git worktree
add`, the submodule directories linked to the main checkout as a lane's are, each with its own
build directory and sandbox worker; their test binaries differ by digest. The turn walk's own
`turn_probe` child, release, `22060_A1_01_Plans.pdf` p1, under `tools/bounded.sh --lock --clock
--nice 0`, each child's one-minute load beside it. Every child ran at a load of 11.2 to 18.7, so
every child is one the brief's ceiling of 32 admits. Milliseconds, `turn`:

| hold | order | F median (min) | M median (min) | rank test |
|---|---|---|---|---|
| 1, 16 an arm | F M M F | 175.2 (160.0) | 182.7 (167.3) | z = −1.92 |
| 2, 16 an arm | M F F M | 173.7 (160.9) | 175.7 (165.8) | z = −1.24 |

`step`, which decodes nothing: 39.7 against 40.5, then 39.1 against 39.1. Main leans slower by 2 to
7 ms in median, under the spread inside either arm (F 160.0 to 217.4 in hold 1), and neither hold
separates the arms. Of 64 children one read past the band, an F child at 217.4.

## `personwithdog`'s step

Read on main first, before any A/B of it: eight children at loads 15.8 to 19.6 read `step` 98.0 to
104.7, median 100.8, inside its band to 127.10. Record 2652's 132.55 does not recur, so no A/B of
it is owed.

## Decision

Nothing separates main from the last commit that held the row, so there is nothing to bisect and
no band moves. The walk's child reads `22060`'s `turn` about 40 ms under its ceiling at a quiet
hour on either commit; record 2652's 224.57 came from a walk, not from this child, and the walk
afterwards (below) is the reading of the row in its own setting.

## The walk afterwards

`TURN_WATCH="22060 personwithdog" tools/state.sh --round 2656 turn` on this round's tree (main and
ADRs 5453 and 5454, which reach no code the walk's child runs), 2026-12-09 from 13:48, one-minute
load 16 to 13 through its children: exit 0, 36 figures judged, 0 outside. `22060` `turn` 185.82
(band to 216.30), `seventh` 184.33, `step` 41.12; `personwithdog` `turn` 75.36, `seventh` 70.14,
`step` 111.89 (to 127.10). Both watched rows are inside on all three figures, and the in-band lines
are in the log because of ADR 5454's filter.
