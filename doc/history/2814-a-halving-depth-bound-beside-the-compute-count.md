# 2814 — A halving-depth bound beside the compute count

Lane 5, in `pdf-viewer-lane5` (`main` at `75a66e3d1`). ADR 6518's owed first answer, and three stale
comments from round 2789's corners.

**The bound (ADR 6717).** `raster-gpu`'s `flattens_within` asks the depth cap's bound, then
`edges_at_most`, then the count, and only the count says no, so no verdict moves. `edges_at_most` takes a
curve's points from `halving_depth_bound`, ⌈log₄(M / tolerance)⌉ plus a level of slack, where `18·d·s`
stays within the tolerance (`s` the `f32` spacing at twice the largest coordinate, tolerance ≥ `2^-10`),
and counts every other curve. Tests first: a property sweep of 19 200 curves, a planted curve at `2^23`,
the 9e8 arches, and the three answers deciding as the count does. Three failed against the unguarded
bound, all pass with the guard. A tiny far curve does not halve to the cap (ADR 6469's reason; the first
planted curve counted 8), but the unguarded bound is four times short on one, so ADR 6717 corrects it.

**Measured.** `compute_count` prints a digest of the priced frames, and builds without and with the bound
ran page by page, alternating. The `hypot` build was no cheaper (ISO p101 priced encode 6.90 against 4.53
ms). libm's roots outweighed the walk in the profile, so the bound compares squares. Second sitting, load
32–48, least of 56 frames: ISO p101 4.11 → **2.73 ms** (uncounted 0.88), `issue19802` 1.43 → 0.92,
`bug1815476` 1.81 → 0.99, every text page down. Every page's digest was one across builds and arms.

**The comments.** `soft_masks.rs`'s grey 0.516, twice, is re-derived from the shipped cyan (0, 159, 228)
by §10.4.2.2 as 0.466, and the old-route middle column as about 71. The "254" could not be re-derived
and went. No assertion rested on either. `drawn_through_the_intent.rs` already quotes (230, 0, 126).

**Ledger.** §10.7.2 stays `implemented`. Teaching Stage 5 re-read and stamped (`raster.rs` changed).

**Gates.** `final.sh` over `raster-gpu`, its seven reverse dependencies and `pdf-model`: fmt, clippy,
bins, windows, doc, fuzz 0; nextest 0 (5073, audit difference 0). conformance 100 on Stage 5's stamp,
then stamped. raster_golden 0 (held 974, moved 0), corpus 0, drawn_while_read 0. turn_path 101:
`issue19802` judged inside, ISO p101 not judged (load 89–126), the Type 3 tiling outside. A/B of that
page, digests equal: its step's encode follows the load (2140, 1554, 1052, 942 ms at load 177, 105, 88,
51), not the build, and priced equals uncounted. launch_path 137, the wrapper's 6 GiB tree at the link.
Under 12 GiB, 101: the heap rows want `launch_heap` built, and `bug1815476`'s instructions (44 335 k,
−1.1 %) and high-water (25.1 MiB) fell below their bands, unresolved. Conformance rerun after this: 0.

**Left, in order.** (1) `bug1815476`'s two launch figures: `tools/state.sh launch` on this branch and on
main. (2) A bound kept per stored outline, scaled by the view's norm, so a replayed glyph skips the walk.
(3) The oracle re-measured against the corners (A2260).
