# 4024 — A higher part 2 identification meets a lower target

Session 2376. Status: **accepted**. Context: `doc/questions/A1248` (the owner, 2026-11-29, option
2); review 2341 finding A03; ADR 3979, whose second half this is; ISO 19005-2 sections 5.2 to 5.4
and 6.6.4.

ADR 3979 made a letter below the target fail `metadata/identification-conformance-level` (B at 2u,
B or U at 2a) and left a letter above it passing until Q1248 was answered. The owner chose the
reading in which clause 5's levels nest: Level A meets every requirement of the part (5.2), and
Levels U and B are the same requirements less exemptions (5.4, 5.3). So a file stating A is a 2b
and a 2u file, a file stating U is a 2b file, and the literal one-letter-per-level reading of
6.6.4 is not taken.

The predicate already behaved this way, so no verdict changes. What changes is the reason
written beside it, and a test over every identification row a target binds, so that
`identification-declares-level-a`, which binds only at 2a, is in the verdict too.

**Cost**: none. The converter writes the target's letter (`identification_properties`).

Test: `table::metadata::tests::a_part_two_claim_meets_every_target_at_or_below_its_level`.
