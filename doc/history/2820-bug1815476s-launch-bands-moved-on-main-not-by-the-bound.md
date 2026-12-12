# 2820 — `bug1815476`'s launch bands moved on `main`, not by the bound

Lane 5, in `pdf-viewer-lane5`, branch `round-2820`: round 2814's commit rebased onto `main` at
`977595007`, and this round's settling of the two gates that commit left at 101.

**Launch (ADR 6765).** The gate's test binary and `launch_heap` were built twice from one target
directory, once from `main` and once from it with round 2814's `raster-gpu` sources. Each build was
copied aside, and the six runs alternated under the gate's `--clock` hold at loads 31 to 151. On
`bug1815476.pdf`, `main` read 44334.4 to 44336.6 thousand first-frame instructions, 27.818 to 27.839 MiB of
heap and 24.91 to 25.61 MiB of high-water. With the bound it read 44334.5 to 44334.6, 27.825 to 27.827 and
25.12 to 25.44. Both draw 1522 commands, and every other figure of the six rows held its band. So the
bound did not move them; `main` did, after `aff941c74`, whose message records the walk passing whole on
12-10. Round 2667's log of 12-09 reads 45457.5 thousand, 37.08 and 37.5 MiB. The window's 99 commits
include `2515c5784` and `be3ebea93`, which close a decode's copies, the DCT frame's among them. This
page's 4958 × 207 frame is 3.92 MiB at four bytes a sample. That is a candidate, not a bisection. The
three bands were retaken by the file's own rules over the six runs (43891 .. 44780, 25.03 .. 30.63,
22.0 .. 28.5). `tools/bands.sh retake` writes the machine's clock bands, not a row's clock-free ones.

**Turn (ADR 6766).** The gate's child was run for both rows from copied builds, alternating, three pairs.
The load never fell under 26 (31 to 186), so these are pairs, not judged figures. ISO page 101's step was
quicker on the branch in every pair, 6.83 / 6.69 / 8.44 ms against 11.87 / 8.51 / 8.69, its encode
3.1 / 2.9 / 3.5 against 7.3 / 4.7 / 4.7. The Type 3 tiling ran the same user instructions under
`perf stat`: 1093.6 and 1091.6 thousand million against `main`'s 1091.4 and 1093.1. Its walls follow the
load. The gate judged 21 figures and found 3 outside. ISO's step was 6.71 ms against 3.62 .. 5.27, a band
taken at load under ten on 11-04. Type 3's seventh was 3259 and its step 1123, at load 24, with its turn
inside where round 2814's was outside. Neither miss is the bound's, and the ISO band waits for an idle
machine's retake.

**Left, in order.** (1) Round 2814's item 2: a bound kept per stored outline, scaled by the view's norm,
so a replayed glyph skips the walk. (2) The oracle re-measured against the corners (A2260).

**Ledger.** No clause touched; §10.7.2 stays `implemented`.

**Gates.** `final.sh` over `raster-gpu`, its seven reverse dependencies and `pdf-model`: fmt, clippy, bins,
windows, doc and fuzz 0. nextest 0 (5082 passed, audit difference 0). conformance 100 on this record's
placeholder, rerun after it: 0. turn_path 101, its three outside named above. launch_path 0 (49 banded,
none outside), corpus 0, raster_golden 0 (held 974, moved 0), drawn_while_read 0.
