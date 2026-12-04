# Q1865 — May shared values (C1) raise one open-memory figure that the allocator, not the code, holds?

Source: round 2518 (review 2498's construction C1, the fourth lane's F2 under A1759), ADRs 4413, 4414 and 4416.
Status: **open** — answered when `A1865-may-shared-values-raise-one-open-memory-figure-the-allocator-holds.md` exists beside
this file.

## Why it needs the owner

The standing rule is that a regression fails the gate and a band is never moved to admit one. Round 2518 makes the parser
share dictionaries and arrays (`Arc`) instead of copying them. On the launch walk, one figure leaves its band upward:

| figure | band | main | round 2518 |
|---|---|---|---|
| `Well-Tagged-PDF-WTPDF-1.0.pdf` open allocation | 0.7 .. 0.9 MiB | 0.81 | 0.94 |

All of the following were measured on the walk's own child process, reproducing the walk's figure on main exactly.

**Everything else moves the other way:**
- The open's instruction counts fall 4 % to 27 %, and page one's 1 % to 10 %. Eleven figures leave their bands **downward**.
- The other five documents' open allocation falls: AN001 from 0.34 to 0.28 MiB, ISO 32000-2 from 2.97 to 2.89 MiB.
- Six audit findings whose files needed gigabytes on main now peak at a few to 66 MB.

**Why the one figure rises:**
- The walk's figure is the child's anonymous high-water mark less its baseline.
- With dhat, the open's live heap peaks at 1.30 MB on this tree against 1.48 MB on main. The whole child allocates 120 MB against 137 MB.
- The extra 135 KiB is pages glibc's per-thread arena keeps resident after the parse. It is not memory the code holds.
- With `glibc.malloc.arena_max=1` the two trees swap places: main reads 1.16 MiB and round 2518 reads 0.93.
- The round found no change short of undoing C1 that brings the figure under 0.9.

So the gate's rule and the construction disagree. Either the rule bends for this one figure, or the instrument changes, or C1
stays out. That is the owner's decision, not the orchestrator's.

## Options

1. **Accept C1 and retake the Well-Tagged open band** around the new figure, once, with the breakdown above recorded in its ADR.
   The eleven improved bands are retaken downward at the same time, by `doc/checks/launch-path.toml`'s procedure.
2. **Change the instrument.** The open-memory figure would count what the open allocates and keeps live: the live-heap peak from a
   counting allocator in the walk's child, which round 2502's harness already has. Resident high-water would stay a separate, coarser
   figure. Every band is then retaken once on the new instrument, and C1 merges under it.
3. **Keep C1 out.** The six copy-site fixes and the instruction savings wait for a construction that does not move this figure.

## Recommendation

Option 2, and option 1 in the meantime if the owner prefers not to wait for the instrument change.

The figure is meant to catch code that keeps more memory, and here the code keeps less. A figure that one allocator setting
reverses is measuring the allocator. Until either option is chosen, round 2518 stays committed on its branch and unmerged. The
fourth lane pauses, as A1759 asks once F0 to F2 are done or waiting.
