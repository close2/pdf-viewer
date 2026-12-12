# 2832 — A stored outline keeps its halving figures, and a replayed glyph skips the walk

Lane 5, in `pdf-viewer-lane5`, branch `round-2832` from `main` at `dff643fd3`. Round 2814's item 2.

**The bound (ADR 6861).** `OutlineHalving` holds seven numbers per stored outline, read once in its own
space on the first price (a `OnceLock` on `StoredOutline`): the longest second difference, the least
span, their largest ratio within one curve, the largest `|x|` and `|y|`, and the counts. At a view,
`depth_at` bounds every curve's `halving_depth_bound` by one depth from the transform's singular values
and the rounding of `apply`, and asks ADR 6717's guard at the largest coordinate the stored extent and
the view allow. `flattens_within` asks it first, then the per-curve walk, then the count; only the count
says no. A first build used the Frobenius norm, `√2` loose on a conformal view, and hid the guard from
the planted test; the singular values replaced it.

**Tests.** A sweep of 60 outlines under 144 views: the outline's bound never below the count, every
curve's own depth at or below the outline's, nine in ten page-drawn outlines answered, some far ones
declined. The planted curve stored at the origin and moved to `2^23` by the view declines and reaches
the count. Without the guard three tests fail (the sweep, the verdict test at 127 against 128, the
planted glyph); with it all fifteen flatten tests pass.

**Measured.** `compute_count`, before and after builds alternating, two passes, load 25–28, priced
encode of the zoom step, least of 28 frames: ISO p101 2.72 / 2.98 → **0.92 / 0.99 ms** (uncounted
0.77–1.01), `issue19802` 0.90 / 0.95 → 0.35 / 0.44, `bug1815476` 0.88 / 1.16 → 0.58 / 0.70. Every
page's digest was one across builds, arms and passes, and is round 2814's. The load never fell under
10, so ISO p101's `step_ms` band was not retaken (ADR 6766).

**Ledger.** §10.7.2 stays `implemented`. Teaching Stage 5 re-read whole and stamped (`raster.rs`
re-exports the new type; the stage states nothing it decides).

**Gates.** `final.sh` over `raster-gpu`, its seven reverse dependencies and `pdf-model`: fmt, clippy,
bins, windows, doc and fuzz 0. nextest 0 (5090 passed, audit difference 0). conformance 100 on this
record's placeholder, rerun after it: 0. launch_path 0 (49 banded, none outside), corpus 0,
raster_golden 0 (held 974, moved 0), drawn_while_read 0. turn_path 101, load 26–104: 24 judged, 8
outside. Read page by page with `compute_count`, digests equal: Plans' and `issue14415`'s steps with the
figures were no slower (13.35 / 13.74 against 13.46 / 14.29 ms; 9.11 / 10.31 against 11.45 / 10.61),
and `shared-resources` p2 (3 commands, encode 0.05 ms) 1.41 against 1.48. The Type 3 tiling's pair at
load 58–115 settles nothing (1772 against 1262 ms; its own arms differ by 344).

**Left, in order.** (1) The Type 3 tiling's and `shared-resources` p2's turn rows A/B'd by the gate's
child at a quiet load. (2) ISO p101's `step_ms` band, retaken at an idle machine (ADR 6766). (3) The
oracle re-measured against the corners (A2260). (4) ADR 6518's other pages under the figures.
