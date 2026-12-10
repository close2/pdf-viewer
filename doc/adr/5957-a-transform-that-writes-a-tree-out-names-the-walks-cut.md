# 5957 — A verb that writes a name or number tree out names the walk's cut

Session 2719. Status: **accepted** and **built**. Context: ISO 32000-2 §7.9.6, §7.9.7, §7.7.4,
§14.7.4.4; CLAUDE.md principles 1 and 3; review 2497 finding D05; ADR 5689, `doc/questions/A1746`.
Code: `crates/pdf-transform/src/merge.rs` (`tree_entries`, `tree_cut_short`),
`crates/pdf-transform/src/split.rs` (`carry_name_trees`), `crates/pdf-transform/src/update/structure.rs`
(`parent_tree`, `id_tree`, `Incoming::holder_ids`), `crates/pdf-archive-convert/src/actions.rs`
(`Reach::site`). Tests: `pdf-transform` `merge::a_merge_names_a_name_tree_cut_at_the_walks_bound`,
`split::a_piece_names_a_name_tree_cut_at_the_walks_bound`,
`update::structure::tests::an_identifier_tree_past_the_walks_bound_is_not_carried_cut_short`;
`pdf-archive-convert` `actions::tests::a_script_tree_past_the_walks_bound_cuts_the_reach`.

## Context

ADR 5689 bounded the whole-tree walk and left the bare forms (`name_entries`, `number_pairs`)
stopping at the bound in silence for callers outside `pdf-model`. Four of them write what they
read: `merge` and `split` carry a source's `/Names` trees into the output, the structure update
rewrites the holder's `/IDTree` and `/ParentTree`, and the PDF/A converter decides which action
objects nothing performs from the `/JavaScript` tree. Each read a cut tree as a whole one, so a
file past the bound lost entries from its output, or had an object declared unperformed, with
nothing said. A tree past the key-byte bound costs a 70 KiB file: 1 025 keys naming one 64 KiB
string.

## Decision

1. **Every one of them takes the `_within` form and records the cut on the document's channel**
   (A1746), so the cut reads as "not fully read" wherever the document is reported.
2. **What it does with the cut is its verb's.** `merge` and `split` carry the entries before the cut
   and warn by tree and bound that the rest are not carried, beside their other per-tree warnings.
   The structure update refuses the graft — its existing refusal for a parent tree past its own
   bound now covers the walk's bound and the `/IDTree` — because a rewritten tree that drops
   identifiers is a broken tree, not a shorter one; the holder's identifiers are read once, with
   the incoming tree's, and carried to the write. The converter reads a cut tree as a cut reach,
   as it already read a chain past `MAX_DEPTH`, so nothing past the cut is taken out.

## Consequences

- The bare forms' remaining callers are `pdf-model`'s own (attachments, collections, script sites,
  the PDF/UA filing) and the census examples; review 2497's D05 is closed for the crates it named.
