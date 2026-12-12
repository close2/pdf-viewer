# 2851 — Round 2842's turn misses, read against `main`: none is the window's

Lane 3, branch `round-2851` on `round-2842` (`01ff0e35b`, on `main` `02f447388`). ADR 7013. Round 2842's held
`turn_path` (four figures outside) read row by row, and its `launch_path` run to the end.

**Method.** The turn test was built twice in release and copied aside. One copy is `main` in its own target
directory, with `pdf-model` and `pdf-sandbox` at `02f447388`; the other is the branch. The gate's child ran
twelve pairs a row, the arms alternating, under the walk lock, with the load beside each child (5.1 to 356).
Two Plans children an arm also ran under `perf record` of user instructions.

**Plans p1.** The window never reaches this page. Its frames are 26 MB, under the floor, each with a `/SMask`,
and drawn in tiling cells. Without the core-warming spin, the instructions match per symbol to 1 %
(10 333 / 10 344 against 10 321 / 10 476 samples). The branch's turn was quicker in six pairs of twelve. At
load 5 to 8 every figure on both trees is inside its band (turn 164 to 174 ms on `main`, 171 to 180 on the
branch, band ..216.3). The gate's 236 was the load.

**issue12841_reduced p1.** The page shows about 8 % of an 80 MB frame, so the branch decodes the window, and
the conversion runs over it alone. Its turn was quicker in eleven pairs (least 62.35 ms against 75.32, both
under the band's 78.10). The step is the same upload on both trees, 4.05 to 6.54 ms, under its 6.52 floor
on either. That is the machine, which read it 8.28 to 9.41 earlier today.

**launch_path.** Round 2842's 137 was the 6 GiB ceiling killing the link. Built outside it, the walk read 101
the first time: its gate builds the worker, but not the `launch_heap` example or `pdf-script-worker` with its
`script_first_run` example, and none was in this lane's target. Built, the walk ran as the gate runs it.
It exited 0 at load 6.6: 49 figures banded and none outside. `bug1815476`'s first frame read 44 340.5
thousand instructions, its live heap 27.835 MiB and its high-water 25.703 MiB, each mid-band.

**Merge.** Round 2842 can merge; its `turn_path` reads issue12841's three under their bands until they are
retaken. **Bands.** None moved: one quiet gate run is not ADR 1969's retake (ADR 7013 §2). **Ledger.** No
clause touched.

**Gates.** `final.sh`, no code changed, so the walks and conformance: programs 0 (release, outside the
ceiling), turn_path 101 (36 judged at load 4.6 to 11.1, 4 outside: issue12841's three under their bands, and
the Type 3 step 1088.48 at its band's top, ADR 6909), launch_path 0 (49 banded, none outside), conformance 100
on the placeholder and on a 41st line, then 0. ADR 7013 and this record were reworded during the walks.

**Left, in order.** (1) issue12841's three bands and the Type 3 step's, by `tools/bands.sh retake` on an idle
machine (ADR 6766). (2) `final.sh.template`'s launch stage building the two examples (ADR 7013 §3). (3) ADR
6941's leftovers: the strip's premultiplied copy, a window under an `/SMask`.
