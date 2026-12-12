# 7013 — Round 2842's turn misses, read against `main`: none is the window's

Session 2851. Status: **accepted**. Settles round 2842's turn and launch gates (ADR 6941), the way ADR 6909
settled round 2832's. Habit: a turn or launch miss is a regression until a page-by-page reading says otherwise.
Data: `doc/checks/machines/epyc-7301-32-rx580-vulkan/turn-path.toml`; ADRs 6757, 6766.

## What was measured

Two copies of the turn test binary were built in release. One is `main` at `02f447388`, built in its own target
directory, with the branch's `pdf-model` and `pdf-sandbox` sources swapped for `main`'s. The other is the branch.
The gate's child (`turn_probe`, five rounds, `within` unset as both rows state) ran for each row. The arms
alternated and their order was swapped each pair. Timed children ran under the walk lock, and the one-minute
load is written beside every child. Round 2842's gate run read four figures outside: Plans p1 turn 236.41 ms
(band 105.6 .. 216.3), seventh 238.21 (110.5 .. 216.2) and step 60.56 (28.0 .. 50.9). It also read
`issue12841_reduced` p1 step 5.71, under its band of 6.52 .. 11.00.

**Plans p1.** The window cannot reach this page. Its eight images are four 2 480 × 2 630 `DCTDecode` frames,
each with a `DCTDecode` `/SMask`. At four bytes a sample each frame is 26 MB, under the 64 MiB floor
`visible::asked` keeps whole. Every frame is also drawn inside a tiling cell, where `boundary()` gives `None`.
So the branch adds one `Option` per `Do` here. `perf record` of user instructions, two children an arm, splits
the work by symbol. Without the thread-start frame that holds the core-warming spin (793 to 1 750 samples,
following the load), the arms run 10 333 and 10 344 samples on `main` against 10 321 and 10 476 on the branch
(2 M instructions a sample). Every decode symbol matches to within its noise: `zune_jpeg` `decode_mcu_block`
1 225 / 1 154 against 1 275 / 1 200, `Writer::copy` 512 / 528 against 518 / 516, `convert_three` 482 / 462
against 473 / 495. The walls follow the load on either tree. Over twelve pairs the branch's turn was quicker in six,
and so was its step. At loads 17.8 to 28.6 either arm read 159 to 340 ms. At loads 5.1 to 7.8,
three pairs: turn `main` 163.8 to 174.0 ms, the branch 171.4 to 179.6; seventh 159.2 to 170.1 against 167.7 to
178.8; step 37.7 to 38.7 against 38.5 to 41.0. Every one of those is inside its band. The step, which decodes
nothing, is as far apart as the turn, so the 2 to 6 % at that load is the two binaries, not the decode. At loads
147 to 356 one pair read 747 and 359 ms, and `main`'s gate logs read 120 to 404 ms on this row (ADR 6909).

**issue12841_reduced p1.** This page's 5 280 × 3 792 photograph is past the floor. The page shows about 8 % of
it, so the branch asks its decode for that window. The colour conversion (`convert_channels`) then runs over
the window's samples, where `main` converts the whole frame and cuts it at the `Do`. Its interpretation
read 54 to 124 ms against `main`'s 67 to 142 over twelve pairs, and its turn was quicker in eleven. Its least
turn was 62.35 ms against `main`'s 75.32, and both are under the band's 78.10. The step is the same
work on both trees: 5 944 384 bytes uploaded, an encode of 0.03 to 0.08 ms, and a transfer of 2.6 to 4.6. It
read 4.05 to 6.21 ms on `main` and 4.13 to 6.54 on the branch, so all but one child on either tree is under the
6.52 floor. The gate runs read 8.28 to 9.41 on this row from 12-11 to 12-12 noon.

**launch_path.** Round 2842's 137 was `tools/bounded.sh` killing the release link at its 6 GiB tree ceiling, as
round 2819's was. The gate also reads programs beside its binary, built by none of its `--build` lines: the
`launch_heap` example and `pdf-script-worker` with its `script_first_run` example. Without them the first walk
here read 101, with twelve "no `launch_heap` beside this binary" and six figures not counted. All of them were
built in release outside the ceiling, and then the walk ran under `bounded.sh` as the gate runs it.
It exited 0 at load 6.6: six documents, 49 figures banded, none outside, none uncounted. `bug1815476`'s first
frame read 44 340.5 thousand instructions (band 43 891 .. 44 780), its live heap 27.835 MiB and its high-water
25.703 MiB, each in the middle of its band. ISO 32000-2 opened warm in 17.50 ms, with page one at 88.2 ms.

**This round's gate run** (the branch, every child at load 4.6 to 11.1, 36 figures judged) read Plans inside
all three bands: turn 168.07, seventh 170.50, step 37.32. It read issue12841 under all three: turn 72.85 (band
78.10 ..), seventh 70.69 (77.60 ..), step 4.28 (6.52 ..). The fourth figure outside is the Type 3 tiling's step,
1088.48 against 1083.90, the band top ADR 6909 found on either tree.

## The decision

1. **None of round 2842's four turn readings is the window's.** Plans runs the same instructions on both trees,
   and its figures are inside their bands at the least of each arm and in this round's gate run. issue12841's step is the same upload on both
   trees, and both read it under the band. Round 2842's commit can merge.
2. **No band moves here.** ADR 6766 allows a retake at a load under ten, and this round's gate run was there.
   But a band is ADR 1969's rule over every run of `tools/bands.sh retake`, and one run is not that. A row
   lowered by hand from one run would fit the band to the figure. issue12841's turn and seventh read under
   their bands on this tree because the conversion runs over the window. That is a win, and it is re-banded on
   purpose by the retake. Its step reads under on `main` too, so the retake answers it on either tree. Until
   then the branch's `turn_path` reads 101 on these three, and the merge reads them against this ADR.
3. **A launch walk is built as a whole.** A gate run's `--build` lines name the worker. The launch walk also
   reads `launch_heap` and `script_first_run`, and the target directory of a lane that last built them for
   another tree holds no copy. A round that runs `launch_path` builds them first, outside the ceiling.

## Consequences

- The branch's `turn_path` exit is read against this ADR. A Plans miss at a load over ten, on either tree, is the
  machine's, and so is an issue12841 step under its floor, until an idle retake says otherwise.
