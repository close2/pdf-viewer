# 2314: the third pass of the test-evidence audit

Date: 2026-11-28. Branch `round-2314`, from `6485f55b4`. Worked in a separate audit worktree. This
round was read-only. It continued reviews 2308 and 2311 through what they had not reached:
- pdf-model's `xfa/`, `xmp`, `jpeg2000`, `media/`, navigation and `geospatial/` tests, and its
  remaining uncited tests.
- The pdf-transform tests that 2311 classified by name.
- pdf-font's CFF, Type 1 and substitution tests.
- pdf-signature, pdf-pki, pdf-script and pdf-formcalc.
- The viewer crates' tests that assert a document's behaviour.

## What it did

- Twelve Sonnet subagents classified 2598 tests from their bodies. Their tables are
  `doc/reviews/2314-test-evidence-audit-3/class-*.tsv`. I re-read every finding's row at the
  source, unless its evidence says otherwise.
- The quotation sweep had skipped every test module a parent includes with `mod tests;`. It was
  calibrated with a planted misquote, patched, and rerun over every crate. It found two RFC 5280
  "quotations" that are not RFC 5280's words, and no blockquote miss.
- **No B finding.** Two medium findings:
  - A real CFF `nominalWidthX` is asserted floored because read-fonts floors it.
  - A FormCalc test cites XFA page 1062 for a rule that page does not state.
- About 250 recomputations agree. Among them are the IOGP projection examples, one of which shows
  the held 2019 Laborde table, not the test, to be wrong.

## What it did not reach

- Most of the viewer crates' tests were classed by name.
- The cited tests of pdf-signature and pdf-pki were not read.
- `pdf-media-worker`, `quorra-sound` and `xfa-barcode` were not read at all.

The review's "Not reached" section lists all of it.

**Gates.** None ran. The brief makes this round read-only and forbids every `cargo` command,
because disk is the machine's limit and this lane has no build directory. The round changed only
`doc/reviews/` and `doc/history/`: no code, no ledger row and no test. The tier-1 gate is per-crate
and code-only, so it had nothing to run against. No gate ran (0 of 0).
