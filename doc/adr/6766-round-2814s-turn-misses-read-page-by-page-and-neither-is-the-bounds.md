# 6766 — Round 2814's turn misses, read page by page: neither is the bound's

Session 2820. Status: **accepted**. Settles round 2814's turn gate (ADR 6717). Habit: a turn or launch
miss is a regression until a page-by-page reading says otherwise; ADRs 1519, 2660, 6518.
Data: `doc/checks/machines/epyc-7301-32-rx580-vulkan/turn-path.toml`.

## What was measured

The gate's own child (`turn_probe`, five rounds each) was run for two rows from two copied builds of the
turn test: `main` at `977595007`, and the same tree with round 2814's `raster-gpu` sources. The runs
alternated `main` and branch, three times, under the `--clock` hold. The one-minute load never fell under
26 in the round's three hours (31 to 186 at the children's starts), so these are pairs, not judged figures.

**ISO 32000-2 page 101** (3007 commands). The branch's step was quicker than `main`'s in every pair: 6.83,
6.69 and 8.44 ms against 11.87, 8.51 and 8.69. Its encode was 3.11, 2.94 and 3.54 against 7.30, 4.66 and
4.73. The turn was 30.9, 30.9 and 43.6 against 53.5, 53.0 and 34.9. The gate's own run on the final source
judged this row at loads 26 to 31. Turn 27.99 ms and seventh 29.89 are inside their bands. Step 6.71 is
outside 3.62 .. 5.27, a band of 2026-11-04 taken at loads 7.5 to 9.8 (readings 4.26 to 4.39). The judged
step's encode is 2.92 ms; the rest of its 6.71 is time outside the encode, which grows with load.

**The Type 3 tiling** (12 224 commands). The two builds execute the same user instructions for one child's
five rounds: `main` 1091.4 and 1093.1 thousand million, the branch 1093.6 and 1091.6, under `perf stat`.
Their walls follow the load and not the build: `main` 2648 to 4059 ms, the branch 3626 to 4009. Round
2814's priced-encode digests for this page were equal across builds. The gate's run on the final source
judged the row from one child at load 24. Turn 2739 ms is inside 1925 .. 2968, but seventh 3259 is outside
1928 .. 3040 and step 1123 is outside 720 .. 1084. Round 2814's judged run had the turn outside and the
seventh inside. A figure that crosses from one edge to the other between runs, on the same work, is moving
with the machine.

## The decision

1. **Neither miss is the bound's.** On ISO page 101 the branch is the quicker tree on the very figure that
   missed, so `main` misses it by more. On the Type 3 page the work is the same to 0.2 %, inside one
   tree's own spread. Round 2814's commit can merge.
2. **The ISO step band is not retaken here.** Its readings were taken on a machine at load under ten.
   A band retaken at load 26 to 31 would hold a busier machine's figure as the quiet one's. The quiet
   retake belongs to the merge's clock hold or to `tools/bands.sh retake --again` on an idle machine.
   Until then, this row's step reads outside at the loads this round saw, on either tree.

## Consequences

- `turn_path` exits 101 on this branch. `main` was not run through the whole gate, but its step read
  slower than the branch's in every pair. The record names each miss with this reading.
