# 6909 — Round 2832's turn misses, read by the gate's own child: none is the figures'

Session 2838. Status: **accepted**. Settles round 2832's turn gate (ADR 6861) the way ADR 6766 settled
round 2814's. Habit: a turn or launch miss is a regression until a page-by-page reading says otherwise.
Data: `doc/checks/machines/epyc-7301-32-rx580-vulkan/turn-path.toml`; ADRs 1519, 2660, 6717.

## What was measured

Two copies of the turn test binary were built: `main` at `dff643fd3` in its own target directory, and the
branch with round 2832's `raster-gpu` sources. The gate's child (`turn_probe`, five rounds, the row's own
`within`) ran for each row, the arms alternating and their order swapped each pair, under the walk lock.
The one-minute load is written beside every child. It never stayed under 16 for a whole pass: it ran
from 9.6 to 306 while the other lanes' suites ran.

**Plans p1, turn** (band 105.6 .. 216.3, 70 commands). Least of seven children an arm: `main` 198.3 ms,
the branch 197.7. The interpretation is 147 to 227 ms of it, `pdf-model`'s work, which the branch does
not change. The figure follows the load on either tree. `main`'s own gate logs read 120 to 404 ms on
this row between 12-05 and 12-12.

**issue14415 p1, seventh** (band 24.6 .. 37.9, 959 commands). Both arms read inside and outside.
Over the eight pairs that began under a load of 90, `main` read 34.65 to 77.3 ms and the branch
36.95 to 58.8. The branch was slower in six pairs and quicker in two. So `perf record` sampled one
child of each arm (loads 212 to 300). The figures' one-time walk, `OutlineHalving` initialised inside
`StoredOutline::flattens_within`, is 0.01 % of the branch's samples. Every other `raster-gpu` symbol's
share matches `main`'s to within 0.3 points (`disjoint::tile` 1.49 / 1.62 %, `Topology::of` 0.91 / 0.89,
`deposit_inside` 0.33 / 0.36). The kernel and the driver hold 72 to 75 % of either child.

**shared-resources p2** (`within`). Least of seven children an arm, at loads 10 to 39: turn `main` 1.71
ms, branch 1.79 (band 1.40 .. 2.21); seventh 1.09 against 1.22 (0.94 .. 1.49); step 10.65 against 12.30
(8.85 .. 13.56). At those loads every figure is inside on both trees. The step is the upload: its encode
is 0.04 to 0.07 ms on either tree and its transfer 10.5 to 14.7. At load 26 `main` read turn 2.52 and
step 16.70, past the band as round 2832's 3.31 and 16.86 were. This round's gate run, at load 28 to 31,
read the branch's 2.27 and 16.27, both outside, with a transfer of 14.71 ms.

**The Type 3 tiling** (12 224 commands). The branch and `main` run the same work: 1092.09 and 1092.21
thousand million user instructions per child against `main`'s 1091.77 and 1091.92 (+0.03 %), under
`perf stat`. Round 2820 read 1091.4 to 1093.6 on the trees before it. The walls follow the load. At loads
20 to 306, `main` read turn 2961 to 3215 ms, seventh 2734 to 2934, and step 1182 to 1322. The branch
read turn 2761 to 3796, seventh 2572 to 4422, and step 1001 to 1526. `main` misses the same bands
itself: round 2829's gate run, which is `main` plus a `pdf-model` change, judged this row's step outside
at 1127.58 ms. This round's gate run judged all three of the branch's figures inside: turn 2532, seventh
2710, step 1025.78. On either tree, the judged steps since 12-10 read 999 to 1274 ms, against 800 to 966
from 12-05 to 12-09.

## The decision

1. **None of the eight misses is the figures', and neither is personwithdog's.** This round's gate run
   read that row outside (turn 102.43, seventh 95.92, step 150.00 ms at load 20 to 22). Its encode is
   0.06 ms, and `main`'s round 2819 judged it further out (160.88 and 255.88). Plans and
   `shared-resources` read equal on both trees. The figures' code is 0.01 % of issue14415's child,
   which this round's gate run judged inside at 34.13 ms. The Type 3 tiling runs the same instructions
   to 0.03 %. Round 2832's commit can merge.
2. **The Type 3 tiling's step now sits at its band's top edge on either tree. It is not retaken here.**
   ADR 6766's rule allows a retake only at a load under ten, and no Type 3 child ran there. The step's
   readings since 12-10 are a busier machine's, or a `main` that grew, and no instruction count from
   12-06 is kept to tell which. A retake from these readings would widen the band to fit.
   The quiet retake belongs to the merge's clock hold or to `tools/bands.sh retake --again` on an
   idle machine.
3. **ISO p101's step band (ADR 6766) is not retaken.** The load touched 9.6 only between children.

## Consequences

- The branch's `turn_path` exit is read against this ADR. A miss on these five rows at a load over ten,
  on either tree, is the machine's, until an idle retake says otherwise.
