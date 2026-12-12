# 2847 — The span octaves, built, measured and withdrawn

Lane 5, in `pdf-viewer-lane5`, branch `round-2847` from `main` at `8da7a5ad4`. Round 2844's item 1.

**Built (ADR 6957 §3).** ADR 6861's figures per octave of span below the widest curve, the view read
once, an octave that declines charged the cap. Tests first: a glyph of ADR 6957's described shape (31
curves 0.3 em, one 0.0055 em, 8 lines, stretch 21) failed at 4 194 312 edges and then passed at one cap
and short of two; the sweep held each curve's own depth at or below its octave's; the planted far glyph
still declined. With the guard out of the octave's depth four tests failed (the sweep, the verdict test,
the planted glyph, the new glyph); with it all 16 flatten tests passed. Clippy and fmt 0 on it.

**Measured (ADR 6981).** `compute_count`, `main` against the octaves, alternating, two passes, four
devices an arm, the RX 580, under the walk lock, load 33–74; priced encode of the zoom step, least of 28
frames, before → after (uncounted): `issue13931` 0.660 / 0.674 → 0.744 / 0.686 (0.20–0.23), ISO p101
1.608 / 1.027 → 0.985 / 0.905 (0.86–1.33), `issue19802` 0.358 / 0.410 → 0.373 / 0.443 (0.35–0.38),
`bug1815476` 0.565 / 0.502 → 0.820 / 0.479 (0.47–0.83). Digests one across builds, arms and passes.

**Why nothing moved.** A build writing the octaves of every outline bounded past 100 000 edges (not kept)
drew `issue13931` once: the glyph's widest curve is 0.0196 em, 0.41 px at the step. Its 32 curves sit in
two octaves; the fifteen of 0.0055–0.0098 em decline at every step view (tolerance 0.0036–0.0064 px
against the guard's 0.013) and the other seventeen below a stretch of 21.3. Fifteen curves at the cap is
1 966 080 points against a `most` of 539 000. ADR 6957 took the others to span tenths of an em; they span
hundredths. The guard is right on each curve, so a finer grouping cannot reach it.

**Withdrawn.** No page moved, so the code is not kept (principle 2's benchmark rule); the patch stays in
scratch. ADR 6957's status line points at ADR 6981.

**Bands.** None moved; no code changed.

**Ledger.** No clause touched. No owner audit file edited; `expected-failures-current.json` unchanged.

**Gates.** No crate changes on the final source, so the `-p` set is empty: fmt 0; conformance 100 on
this paragraph's placeholder (and `hostile_shapes`' 50 ms child at load 60), rerun after it: 0.

**Left, in order.** (1) A bound for a curve ADR 6717's guard declines, if one can be derived (ADR 6981
§2: the computed pieces stay in their parent's hull, but the stall it allows has no bound short of the
cap); until then `issue13931` pays about 0.45 ms of its step. (2) The Type 3 tiling's three bands and ISO
p101's step band, retaken at an idle machine (ADR 6766).
