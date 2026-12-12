# 6765 — `bug1815476`'s three launch bands are retaken, because `main` moved them and the bound did not

Session 2820. Status: **accepted**. Settles round 2814's left item 1 (ADR 6717). `CLAUDE.md` principle 2's
memory high-water gate; habit "a turn or launch miss is a regression until a page-by-page reading says
otherwise"; ADRs 2666, 2944, 4533, 6349. Data: `doc/checks/launch-path.toml`'s `bug1815476` row.

## What was measured

Round 2814's `launch_path` left `bug1815476.pdf` below three bands, and could not say whether ADR 6717's
halving-depth bound had moved them. The gate's own test binary, with `launch_heap` beside it, was built
twice from one target directory: once from `977595007` (`main`), once from that tree with round 2814's
`raster-gpu` sources. Both were run under the gate's `--clock` hold, alternating, three runs each, at
loads 31 to 151. None of the three figures has a clock in it.

| figure | `main` (three runs) | with the bound (three runs) | old band |
|---|---|---|---|
| `frame_kinstructions` | 44336.6, 44334.6, 44334.4 | 44334.6, 44334.5, 44334.6 | 44830 .. 45737 |
| `peak_heap_mib` | 27.839, 27.818, 27.820 | 27.825, 27.827, 27.826 | 33.33 .. 40.77 |
| `peak_anon_mib` | 25.609, 25.324, 24.910 | 25.145, 25.438, 25.117 | 33.0 .. 53.5 |

Both trees draw the page in 1522 commands. Every other figure of the six rows held its band in all six runs.

## The decision

1. **The bound did not move them.** The two trees differ by 2.0 thousand instructions at most, which is
   inside `main`'s own spread across its three runs. The heaps differ by under 0.02 MiB, an exact count's
   jitter between children. The 8 MiB round 2814 saw is not this change's.
2. **`main` moved them, after `aff941c74` and before `75a66e3d1`.** `aff941c74`'s message records the walk
   passing whole on 2026-12-10, and round 2667's log of 2026-12-09 read 45457.5 thousand, 37.08 MiB of heap
   and 37.5 MiB of high-water. The 99 commits between them include `2515c5784` and `be3ebea93`, which close
   a decode's copies (ADR 6349), the DCT frame's among them. This page's 4958 × 207 `DCTDecode` image is
   3.92 MiB at four bytes a sample, so two such copies fit most of the 9.2 MiB. The figure was not bisected:
   it is the window and a candidate, not a proof. It is a fall, so no regression is owed an answer.
3. **The bands are retaken by the file's own rules over the six runs.** The count uses the observed range
   widened by one per cent, rounded outwards (43891 .. 44780). The heap uses the allocation rule rounded to a
   hundredth (25.03 .. 30.63). The high-water uses the same rule rounded to half a mebibyte (22.0 .. 28.5).
   `tools/bands.sh retake` takes a machine's clock bands, so it does not write these: a row's
   clock-free figures are written in the check file by hand, as every earlier "Moved for" line was.

## Consequences

- With this row green, round 2814's launch miss is explained and its commit can merge beside this one.
- Without `launch_heap` built, the heap rows fail as `FAILED`, not as `OUTSIDE`. Round 2814's wrapper
  skipped that build, so the figure that moved most, the heap, was hidden behind a build complaint. Only
  the two figures it could print looked like the change's.
