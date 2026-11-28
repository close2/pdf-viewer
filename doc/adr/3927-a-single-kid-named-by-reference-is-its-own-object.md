# 3927 — A single kid named by reference in `/K` is read as its own object

Session 2306. Status: **accepted**. Context: ADRs 3725, 3809; ISO 32000-2 §14.7.2 (Table 355).

## Context

The redaction's walk of the structure tree (`redact/traces.rs`, `kids`) read `/K` through
`get_key`, which resolves a reference. Table 355 lets `/K` hold one kid, and a kid that is an
element named by reference came back as a dictionary, so the walk placed it as an element written
directly in its parent. The round's probe (ADR 3925) showed it: a paragraph that was the root's
only kid, with an `/Alt`, kept the `/Alt` over a sequence the removal reached, because its
restatement was looked for inside the root, where no dictionary stands.

## Decision

`kids` reads `/K` as written: an array, a reference to an array (resolved), or one kid, which stays
a reference where it was one. The new element of a split is written into a `/K` the same way
(`split::insert_after`). `a_nested_element_a_copy_partly_lost_is_split_in_its_parent` holds it:
its root's `/K` is `7 0 R`, and the paragraph loses its `/Alt`.
