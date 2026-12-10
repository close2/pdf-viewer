# 5809 — An ICC table's stated size is checked against its tag before room is reserved

Session 2700. Status: **accepted** and **built**. Context: ICC.1:2022 clauses 10.8–10.12, CLAUDE.md
principle 3; review 2495 finding L07, review 2498's R03.
Code: `crates/pdf-colour/src/icc.rs` (`holds`, `parse_curve`, `parse_mft`, `parse_clut`).
Test: `pdf-colour` `tests/stated_sizes.rs`'s `a_short_table_reserves_nothing_its_tag_does_not_hold`.

## Decision

Before each reservation from a header's count — a `curv`'s points, an `mft`'s input curves, grid
samples and output curves, a v4 CLUT — `holds` asks that `at + count x width` lies within the tag,
as `holds_the_sample_array` does for a Type 0 function. A 200-byte profile stating a 45^4-sample
table reserved 16 MiB before its first read failed; it now reserves nothing.
