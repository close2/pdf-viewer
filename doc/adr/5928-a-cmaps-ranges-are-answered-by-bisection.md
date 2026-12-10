# 5928 — A `CMap`'s ranges are answered by bisection

Session 2715. Status: **accepted** and **built**. Context: ISO 32000-2 §9.7.5.3, §9.7.6.2, Table 118
(`/UseCMap`), §9.7.4.3 (the first specification is used); review 2492 finding U07, gathered by review
2498's R08.
Code: `crates/pdf-font/src/cmap.rs` (`Mapping::spans`, `Mapping::reindex`, `Mapping::get`, `Span`).
Tests: `pdf-font` `cmap::tests::a_code_in_the_last_of_many_ranges_is_found_by_bisection`,
`cmap::tests::overlapping_ranges_answer_by_file_order`.

## Decision

When a file's mappings are laid over what it inherited (`Mapping::override_with`, the one place every
parsed `CMap` passes, and `CMap::identity`), the ranges are made disjoint spans sorted by their first
code: each range in file order contributes only the codes no earlier range covered, found as the gaps
in a merged union of the earlier ones, so precedence is the file order the walk used and the build is
`n log n` however the ranges overlap. `get` bisects the spans; a `cidrange` still counts from its own
range's first code. The ranges stay as written for `sections_as_read` and the census readers, and the
spans are charged to `resident_bytes`. 2^20 codes in the last of 2^15 ranges took 22.7 s on `main`
and 0.3 s here; a registered CJK `CMap` of 16 000 ranges asks fourteen comparisons a code.
