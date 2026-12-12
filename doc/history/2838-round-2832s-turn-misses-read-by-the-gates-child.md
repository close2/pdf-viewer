# 2838 — Round 2832's turn misses, read by the gate's own child: none is the figures'

Lane 5, in `pdf-viewer-lane5`, branch `round-2838` on `round-2832` (`cc0bab50a`, on `dff643fd3`).
Round 2832's held `turn_path` (8 figures outside), read row by row (ADR 6909).

**Method.** The turn test was built twice, `main` (`dff643fd3`) in its own target directory and the
branch, and copied aside. The gate's child ran for each row with the row's `within`, the arms
alternating, under the walk lock, with the load written beside each child. It never held under 16 for a
pass (9.6 to 306), so a child waited for 16, then for 24, and the Type 3 row went to `perf stat`.

**The eight.** Plans' turn: least of seven an arm 198.3 (`main`) against 197.7 ms, both inside. Most of
it is interpretation, which the branch leaves alone. `shared-resources` p2: turn 1.71 / 1.79, seventh
1.09 / 1.22, step 10.65 / 12.30, all six inside at the least, and its step is the upload (encode 0.05
ms); `main` read 2.52 and 16.70 at load 26. issue14415's seventh: both arms inside and outside
(`main` 34.65 to 77.3, branch 36.95 to 58.8, eight pairs under load 90). `perf record` of one child an
arm puts the figures' walk at 0.01 % of the branch's samples, and every other `raster-gpu` symbol's share
matches. The Type 3 tiling: 1092.09 / 1092.21 thousand million instructions against `main`'s 1091.77 /
1091.92. `main`'s step read 1182 to 1322 ms at loads 20 to 306, and round 2829's gate run (main plus
`pdf-model`) judged it outside at 1127.58. None of the eight is the figures', and round 2832 can merge.

**Bands.** None moved. The Type 3 tiling's step sits at its band's top on either tree: judged steps read
999 to 1274 ms since 12-10, against 800 to 966 before. ADR 6766 retakes a band only at a load under
ten, and no child ran there, so a retake now would widen it to fit. ISO p101's step band is not
retaken either: the load touched 9.6 only between children.

**Ledger.** No clause touched.

**Gates.** `final.sh` over `raster-gpu`, its seven reverse dependencies and `pdf-model`, on the final
source: fmt, clippy, bins, windows, doc and fuzz 0; nextest 0 (5090 passed, audit
difference 0); conformance 100 on this record's placeholder, rerun after it: 0. turn_path 101: 30
judged, 5 outside. personwithdog's three (encode 0.06 ms; `main`'s round 2819 judged it further out)
and `shared-resources`' turn 2.27 and step 16.27, whose transfer is 14.71 ms. issue14415's seventh
(34.13) and all three Type 3 figures were inside. launch_path 0 (49 banded, none outside), corpus 0,
raster_golden 0 (held 974, moved 0), drawn_while_read 0. ADR 6909 and this record were reworded
during the walks, which no code stage reads.

**Left, in order.** (1) The Type 3 tiling's three bands and ISO p101's step band, retaken at an idle
machine (ADR 6766). (2) The oracle re-measured against the corners (A2260). (3) ADR 6518's other pages
under the figures.
