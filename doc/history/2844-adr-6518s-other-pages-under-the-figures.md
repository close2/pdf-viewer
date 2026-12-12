# 2844 — ADR 6518's other pages under the figures, and the narrow curve left on the walk

Lane 5, in `pdf-viewer-lane5`, branch `round-2844` from `main` at `81233d7a8`. Rounds 2832 and 2838's items.

**The oracle against the corners (A2260): already done, closed here.** `96e5393b3` (round 2789) derived the
corners from the shipped press. `ed6c64992` (round 2797) walked the oracle on them: before, six pages off
their lists, one moved by the corners and five by this machine's fonts; after, exit 0, every page as held.
`d263791a4` (round 2807) re-derived the three tables measured on the swatch from the shipped corners, the
walk again exit 0 with every held list unchanged. Nothing is left unmeasured.

**Measured (ADR 6957).** `compute_count`, `main` against the same tree with `raster-gpu`'s sources at
`4a9b71d59` (before the figures), release builds in their own target directories, alternating, two
passes, four devices an arm, the RX 580, under the walk lock, load 23–41. Priced encode of the zoom step,
least of 28 frames, before → after (uncounted): `issue13931` 0.72 / 0.77 → **0.63 / 0.66** (0.17–0.22),
`xfa_filled_imm1344e` 0.47 / 0.48 → 0.25 / 0.27 (0.20–0.25), ISO p1 0.35 / 0.57 → 0.17 / 0.26
(0.16–0.26), `opt_demo` 1.12 / 1.30 → 0.72 / 0.67 (0.58–0.98). `PDF20_AN001-BPC`, `issue14415`, Plans and
`bug1743245` show no count on either build: ADR 6717 had taken it. Digests one across builds, arms, passes.

**What is left on the walk.** A build writing one line per ask (reverted) drew `issue13931` once: 3 854 of
6 592 asks answered by the figures, 2 738 by the per-curve walk, the count never. All 2 738 are one Calibri
glyph (32 curves, 8 lines) whose narrowest curve spans 0.0055 em, 1/50 of the others: at a stretch of 21 its
relative tolerance is 0.0036 px, and ADR 6717's guard at three levels and `f32`'s spacing at the page's
coordinates reads 0.013. One curve declines the whole outline. The guard is right; a sound bound charges the
curves the figures cannot answer for at the depth cap, per span octave (ADR 6957 §3): 131 600 edges against
a `most` of 539 000. Designed, not built: the round's first hour went to a walk-lock queue (lane 7's turn
walk), and a code change owes the turn and launch walks behind the same lock.

**Bands.** None moved; no child ran at a load under 10 (ADR 6766).

**Ledger.** No clause touched. No owner audit file edited; `expected-failures-current.json` unchanged.

**Gates.** No crate changed, so the `-p` set is empty: fmt 0 and conformance 0, on the final source.

**Left, in order.** (1) ADR 6957 §3's span octaves, failing first on the `issue13931` glyph's shape, the
planted far glyph kept, and `compute_count` re-run on `issue13931`. (2) The Type 3 tiling's three bands and
ISO p101's step band, retaken at an idle machine (ADR 6766).
