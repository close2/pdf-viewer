# 4456 — A scan inside a loop over file-sized data becomes a set or an index

Session 2524. Status: **accepted**. Context: review 2498's R08 ("a `Vec::contains` over file-sized
data is a finding wherever it sits"), reviews 2496 (B06, B11) and 2497 (D09).

**The decision.** Three host-side reads that scanned a list inside a loop over another now look up:

- `form::selected` (§12.7.5.4, Table 234's `/I`) indexes the options by label once, each label's
  occurrences in option order with a cursor past those taken, and holds `/I` and the chosen set as
  `BTreeSet`s. An occurrence is chosen only through its own label, so a cursor never needs one it
  has passed: O((W + M) log M) where W values over M options with `/I` were cubic. The reading —
  `/I` decides a tie, each value takes an occurrence no earlier value took (ADR 2979) — is unchanged.
- `popup::popups` holds the shown windows as a set and the windows output by position, where each
  reply searched both linearly.
- `tab_order::structure` holds the page's annotations and the placed ones as sets.

**Why not an allowance.** The input is linear in the file; only the algorithm was not. A bound
would refuse a large valid page that the index reads in time.

**Costs.** A map or a set a call, freed with it.
