# 5613 — The validator's reference walks remember what they entered, and a cut is "not fully read"

Session 2676. Status: **accepted**.
Context: review 2500, W09; review 2498's constructions C2 and C6; ADRs 4393, 4395, 4396, 4397.

## Context

Two `pdf-archive` walks followed references bounded by depth alone. `equivalent`, which decides
`graphics/separations-of-one-name-agree` (ISO 19005-2 and ISO 19005-4 section 6.2.4.4) and which
`same_parameter` exports to the converter, compared two Separation parameters path by path: arrays
naming one object twice per level are 2^levels comparisons from a handful of objects, with two
stream decodes at each stream pair. `order_references`, which collects the groups an `/Order` array
reaches for section 6.9 (part 4: 6.10), descended `[5 0 R 5 0 R]` inside itself 2^32 times. Both run
in every validation, so in the window's conversion as well (review 2500, W01).

## Decision

1. **`/Order` is read under one `pdf_syntax::Walk` in `Mode::Once`**, with the owner's walk figure
   (`WALK_ENTRIES`, ADR 4396) and the existing depth of 32 as its two bounds. What it collects is a
   set, so an array entered a second time adds nothing: `Once` is exact here, not an approximation.
2. **`equivalent` is one `Comparison` per call**, remembering the *pairs* of indirect objects it
   has entered. A pair met again is taken as agreeing. This is exact as well: every step of the
   comparison is a conjunction, so a pair that disagreed has already ended the whole comparison
   with `false`, and a pair met again either agreed or is still open on the path — a cycle, where
   two graphs no finite walk tells apart are the same object. The memo is of pairs because one
   object may meet two partners and agree with one. Each indirect stream is decoded once a
   comparison. `pdf_syntax::Walk` keys a single object and so does not fit; the comparison uses the
   same `Allowance` and `Cut` types (C6, ADR 4393) instead of a second walk type.
3. **A bound that runs out is a cut on the document's channel** (`doc/questions/A1746`), declared
   with `bound_classes!` as `archive/separation-comparison-{pairs,depth}` and
   `archive/optional-content-order-{entries,depth}`, and listed in `repairs::CUTS`, so the report
   prints it under "not fully read". Past a bound the comparison answers "the same" (the reading
   that cannot manufacture a failure, as before), and an `/Order` that was cut reports no group as
   missing: a group the walk did not reach is not a group the array leaves out. The depth guard of
   the comparison used to answer "the same" in silence; it now says so.

## Consequences

- Both walks are linear in the objects they reach. The tests count it rather than time it: two
  15-level doubling chains compare in 15 pairs, a 20-level doubling `/Order` in 40 entries, and each
  count is 32 767 and 2^20 with the memo or the mode planted back.
- Fixed figures, not tuned: the walk figure is ADR 4396's, the depths are the ones the code had.
