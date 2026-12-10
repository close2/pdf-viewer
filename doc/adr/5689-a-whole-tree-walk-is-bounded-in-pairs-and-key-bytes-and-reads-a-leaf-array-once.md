# 5689 — A whole-tree walk is bounded in pairs and key bytes, and reads a leaf array once

Session 2685. Status: **accepted** and **built**. Context: ISO 32000-2 §7.9.6, §7.9.7, §12.4.2,
§12.7.7, CLAUDE.md principle 3; review 2497 finding D05, review 2498's R01.
Code: `crates/pdf-syntax/src/tree.rs` (`collect`, `Walk`, `Collected`, `MAX_TREE_PAIRS`,
`MAX_TREE_KEY_BYTES`, `number_pairs_within`, `name_pairs_within`, `name_entries_within`),
`crates/pdf-model/src/page_label.rs` (`PageLabels::read`), `crates/pdf-model/src/named_page.rs`
(`NamedPages::read`). Tests: `pdf-syntax` `tree::tests::leaves_that_share_one_array_read_it_once`,
`a_walk_past_its_bound_keeps_the_pairs_before_it_and_names_the_cut`, `name_keys_are_bounded_in_bytes`.

## Context

`collect`, behind `number_pairs`, `name_pairs` and `name_entries`, kept a visited set of `/Kids`
references only. It resolved each leaf's `/Nums` or `/Names` array afresh and had no bound on the
total, so 4096 leaves naming one array of 65 536 pairs yielded 2^28 pairs from a file of a megabyte.
`PageLabels::read` runs it at open, before page one, and capped nothing; `NamedPages::read` capped
after the whole walk.

## Decision

1. **A leaf array named by reference is read once a walk**, by the same visited set as `/Kids`.
   §7.9.6 makes each key the tree's once, so a second reading of one array only repeats keys.
2. **A walk collects at most `MAX_TREE_PAIRS` (2^20) pairs and copies at most `MAX_TREE_KEY_BYTES`
   (64 MiB) of name keys**, each charged before the pair is kept. The standard bounds neither, so
   both are resource bounds. 2^20 is several times the largest named-destination tree a reference
   manual carries.
3. **The `_within` forms take a caller's own cap into the walk and return `Collected`, naming the
   `Cut`**, which a caller holding the document records. `PageLabels::read` and `NamedPages::read`
   do. The three older functions stay as they were for their other callers and stop at the same
   bound.

## Consequences

- A tree past the bound is read as its first 2^20 pairs, and the cut is recorded where the caller
  holds the document. The callers in `pdf-transform` and `pdf-archive` still take the bare form and
  record nothing; moving them to `_within` is their crates' work.
- `PageLabels::read` still decodes each range's `/P` prefix separately (review 2497's D05, last
  sentence), now at most 2^20 times. Decoding it once per distinct string is left.
