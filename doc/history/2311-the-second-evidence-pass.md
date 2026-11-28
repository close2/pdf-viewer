# 2311: the second pass of the test-evidence audit

Date: 2026-11-28. Branch `round-2311`, from `eb4f0f5c5`. This round was read-only. It continued
review 2308, whose branch is not yet on main, through what 2308 had not reached: pdf-font beyond
its metrics files; pdf-model's uncited tests in content, text, annotations, forms and
transparency; pdf-render and render-cpu; pdf-transform; and pdf-archive. It also ran the quotation
sweep over those crates.

## What it did

- Reran 2308's census at this baseline. The quotation script now also searches the held errata
  and `doc/pdfa`, and no longer reports rustdoc's `\[t]he` escape as a miss.
- Five Sonnet subagents classified about 1400 uncited tests. Their tables are
  `doc/reviews/2311-test-evidence-audit/class-*.tsv`. I verified every row that became a finding
  at the source. `scripts/recompute.py` holds this round's recomputations.
- **No B finding, but one candidate.** In a DeviceCMYK group, `[51,102,154]` recomputes by no
  route: identity gives 153, which sibling tests assert, and the press table gives (72,100,133).
  It is recorded as T03 for a fix round to settle.
- The most serious findings:
  - A control assertion that is an identity (`transfer_edge.rs`).
  - pdf-render's blending tests resting on a hand copy of the unsourced CMYK corner table (one
    question with 2308-D01).
  - A §7.9.4 "quotation" that no held text contains (`saving.rs:805`).
- No test in these crates takes its value from another renderer. veraPDF is never treated as
  decisive.

## What it did not reach

About 570 pdf-model tests outside the five named areas, and about 340 pdf-transform tests that
were classified by name only. In pdf-font, the CFF writer, Type 1 and substitution tests were not
read. The review's "Not reached" section lists them.

**Gates.** None ran. The brief makes this round read-only and forbids every `cargo` command,
because disk is the machine's limit and this lane has no build directory. The round changed only
`doc/reviews/` and `doc/history/`: no code, no ledger row and no test. The tier-1 gate is
per-crate and code-only, and so had nothing to run against.
