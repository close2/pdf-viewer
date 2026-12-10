# 2715 — A scan made an index, and the evaluation price read where it stands

2026-12-10, `pdf-viewer-lane6` on branch `round-2715` (fcc5a659f, `main`). The audit lane: the
queue's Q013, review 2498's R08 and R09.

- **2498-R08**, six scans inside per-item loops, each premised by a plant that ran past its bound:
  - **B10** (ADR 5925): a radio set's first holder of each state, read once per set through
    `Document::derived`, keyed by the widgets' `/Parent`. The finding's fixture is linear (every kid
    holds the state, so the walk stops at kid 0); the quadratic set puts the holders after the rest.
  - **B14** (ADR 5926): §12.5.6.3's replies grouped by target once, states kept by (user, model).
  - **B15** (ADR 5927): a comb's drawn characters counted once as a prefix sum, the hit bisected.
  - **U07** (ADR 5928): a `CMap`'s ranges made disjoint sorted spans when its mappings are laid
    together, first-in-file-order precedence kept, answered by bisection.
  - **U08** (ADR 5929): `read_reals` in one pass from the end; a shared Private DICT read once.
  - **U15** (ADR 5930): the CFF writer's strings found by a map. Its shared-Subrs half is output
    that multiplies, not a scan, and stays open.
- **2498-R09** (ADR 5931): argued. The queue's "not built" was stale: round 2685 built the price
  (`Function::evaluation_cost`, `ColourSpace::evaluation_cost`), L01 and L04; round 2681 built Y02's
  exact table. The wide-tuple image half stays unrefused under ADR 1809, as R09 itself reads it.

No ledger row changed (§9.7.5.3, §9.7.5.4, §9.7.6.2, §12.5.6.3, §12.7.5.2.3, §12.7.5.2.4,
§12.7.5.3 stay `implemented`); no owner audit file edited. `StateModel` gains `Hash`, so `fuzz` runs.

**Gates.** `final.sh` over `-p pdf-font -p pdf-model -p pdf-sandbox`: fmt 0, clippy 0, bins 0,
nextest 0 (4131 passed, 24 skipped; audit-diff failed 0, expected 0), rustdoc 0, conformance 100,
fuzz 0, Windows lint 0, release worker 0, corpus 0. Conformance's two failures were this paragraph,
which named the script rather than its exits; fixed, and the two rerun pass.

**Trap.** A hostile fixture can miss its own finding: B10's, as the review wrote it, stops at the
first kid and passes on `main`. Run the plant before believing the test, and when it passes, read
the loop for the item order that makes it walk.

**Left, in order.** (1) 2495-L08. (2) U15's shared Local Subrs. (3) D05's `pdf-transform` call
sites once lane 4's round 2712 has merged. (4) Y05's masked half, if a finding measures one.
