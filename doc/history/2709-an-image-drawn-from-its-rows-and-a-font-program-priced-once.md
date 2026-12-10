# 2709 — An image drawn from the rows it carries, and a font program priced once

2026-12-10, `pdf-viewer-lane6` on branch `round-2709` (c14c9d576, `main`). The audit lane: round
2705's two members left, then its two caveats.

- **2493-Y05** (ADR 5877). Behind no codec the raster is the rows the data reaches into
  (`carried_rows`), and `Parts::stated_height` with `Parts::placement` put it in the top band of
  the unit square, where §8.9.5.1 puts an image's first rows; the interpreter applies the
  placement before the CTM. A picture paired with a mask raster (an `/SMask`, its `/Matte`, an
  explicit `/Mask`) is completed to its rows before the pairing, and `decode`'s callers get the
  completed raster, so every pairing and every flattening sees the grid it saw. Twenty empty
  16384 × 16384 images on one page fit a 256 MiB child; a masked image still costs its grid.
- **2492-U10** (ADR 5878). `PROGRAM_SEAC_OPERATIONS` becomes `PROGRAM_OPERATIONS` and
  `ProgramBudget`, handed to every writer walk: the seac walk, the advance restatements'
  subroutine walks, `readable_font_dicts`, `Closure::of` with its accented components,
  `cff_stretch` and the Type 1 defect walk, which prices a program once before it is drawn,
  translated or proved. `PROGRAM_BYTES` caps what the Type 1 and stretch writers emit.
- **Y03's caveat** (ADR 5880, superseding ADR 4322's last paragraph for these segments). The premise
  was half right: the fork drops an immediate region's bitmap but stores an intermediate region's
  and a pattern dictionary's for the page. `jbig2_within_budget` sums those against `MAX_PIXELS`.
- **D04's caveat** (ADR 5881). The `/Parent` climb stops at its first repeated reference and logs
  `PAGE_TREE_CYCLE`, where a self-parented page went round 1 024 times to the depth bound.

Every test was run against a plant of its defect, and each plant failed. No ledger row changed
(§7.3.8.2, §8.9.4, §8.9.5.1, §7.7.3.2, §7.7.3.4 stay `implemented`), no owner audit file edited;
two public items are new (`Parts::stated_height`, `Refusal::PastItsBudget`), so `fuzz` ran.

**Gates.** `final.sh` over `-p pdf-font -p pdf-model -p pdf-sandbox`: fmt 0, clippy 0, bins 0,
nextest 0 (4123 passed, 24 skipped; audit-diff failed 0, expected 0), rustdoc 0, conformance 100,
fuzz 0, release worker 0, corpus 0. Conformance's two failures were this paragraph and one unmarked
clamp in `carried_rows` (ADR 3477's census); both fixed, and the two rerun pass.

**Trap.** A plant left in place while a formatter runs is formatted into the file: `cargo fmt --all`
in the shell while a background plant held `page.rs` rewrote the planted line, and the restore did
not win the race. Plant, test and restore in one command, and format only after it has returned.

**Left, in order.** (1) The queue's Q013: review 2498's R08 (scans inside per-item loops) and R09
(per-pixel evaluations with no price). (2) 2495-L08. (3) D05's `pdf-transform` call sites once lane
4's round 2708 has merged. (4) Y05's masked half, if a finding measures one.
