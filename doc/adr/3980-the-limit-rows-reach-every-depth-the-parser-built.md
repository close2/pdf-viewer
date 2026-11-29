# 3980 — The implementation-limit rows reach every depth the parser built

Session 2352. Status: **accepted**. Context: review 2341 finding A05; ISO 19005-2 section 6.1.13;
trap 5.

Section 6.1.13 bounds every integer, real number, string and name in the file, at any depth. The
walk that the limit rows and the name-encoding row share stopped at a fixed depth of 64, and it said
nothing when it stopped. The parser accepts nesting to `Limits::max_depth`, which is 256 by default.
So a 200-byte name nested 70 arrays deep was never looked at, and the file passed.

The bound now comes from the document: one more than the `max_depth` it was opened with. A
document's nesting is still bounded rather than trusted, because the parser has already refused
anything deeper. But no value the parser accepted lies beyond the walk, so the bound is never
reached on a parsed file and has nothing to report. A bound that can be reached would have needed
its own finding.

**Cost**: a pathological file nests 256 levels instead of 64. That is a recursion of the same depth
the parser itself made to build the object.

Test: `table::file_structure::tests::a_long_name_nested_seventy_arrays_deep_is_still_judged`.
