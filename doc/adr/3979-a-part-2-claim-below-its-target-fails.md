# 3979 — A part 2 identification below the target's level fails

Session 2352. Status: **accepted**, with one half waiting for `doc/questions/Q1248`. Context: review
2341 finding A03; ISO 19005-2 sections 6.6.4, 5.3 and 5.4.

Section 6.6.4 gives each level its own letter: a Level A file states A, a Level B file states B and
a Level U file states U. Clauses 5.3 and 5.4 exempt Levels B and U from sections 6.2.11.7 and 6.7
only, and section 6.6.4 is in neither exemption. The row `metadata/identification-conformance-level`
accepted A, B or U at every target, and its comment said a predicate is not given the target. That
reason was false: `Examination::target` reaches every predicate. So a file stating B passed at 2u.

The row now compares the letter with the target's level. A letter below the target fails: B at 2u,
and B or U at 2a. A letter above the target still passes: A or U at 2b, and A at 2u. That case is
Q1248's question, whether a higher claim meets a lower target. Both of that question's options fail
the lower claim, and they differ only on the higher one, so this half was safe to build first. When
A1248 is answered, the second half is one more comparison in the same predicate.

**Cost**: none. The converter writes the target's letter by construction
(`pdf-transform`'s `identification_properties`), so only a third party's file changes verdict.

Test: `table::metadata::tests::a_part_two_claim_below_the_target_level_fails_identification`.
