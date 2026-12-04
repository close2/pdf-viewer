# 4415 — R04's copy sites, retired by shared values

Session 2518. Status: **accepted**. Context: review 2498's entry R04 and fix group F2; ADRs 4325,
4413 and 4414; owner's answer A1744; ISO 32000-2 §7.3.10.

**The decision.** The sites review 2498 lists as closed by construction C1 are retired by ADRs 4413
and 4414 with no change at the site, except one: 2490-N09's `byte_strings` copied each string it
read, which no container change reaches, so Table 23's and Table 27's recipient lists hold the
strings' own `Arc<[u8]>` bytes. Each site has a test from its finding's `first_test`, run in a child
under the C8 harness's counting allocator (64 MiB in `pdf-syntax`, 256 MiB in `pdf-model`) and a ten-second processor bound, and each failed
on main — an allocation refused past the ceiling, or the child killed past the processor bound:

| finding | test | on main |
|---|---|---|
| 2490-N09 | `pdf-syntax` `hostile_shapes.rs` `a_recipient_string_named_many_times_is_held_once` | refused at the ceiling |
| 2496-B07 | `pdf-model` `forms_suite` `an_inherited_value_is_shared_down_a_chain_not_copied_per_level` | refused at the ceiling |
| 2496-B08 | `forms_suite` `a_parent_named_by_every_listed_widget_is_read_in_place` | killed |
| 2497-D04, the copy half | `syntax_suite` `a_self_parented_pages_annotations_are_held_once_on_the_climb` | refused at the ceiling |
| 2497-D08 | `syntax_suite` `a_role_map_named_at_every_step_is_read_in_place` | killed |
| 2497-D11, the copy half | `syntax_suite` `a_dests_dictionary_named_by_every_outline_item_is_read_in_place` | killed |

**B07 keeps ADR 2448.** As A1744 asks, no numeric allowance is put on the field tree: the chain of
4096 levels is read whole, each level's resolved entries are a map of handles, and the walk is
bounded by the file's own objects through its visited set.

**Closed by construction, without a test that can fail.** 2491-Q12's clone of a direct resource
entry and 2497-D07's copy of an action's `/State`, `/T` or `/Fields` array are now reference counts.
Neither kept its copies, so the counting allocator's peak cannot tell the two trees apart, and
neither copy dominated the processor time its finding priced: Q12's remainder is the colour space
parsed again per operator (R07's memo, fix group F5), and D07's is the changes list one shared
`/State` builds per action (R01's allowance). Those halves stay open under their own entries.

**Not retired here.** 2490-N12, whose stream data is a copy of each object's extent, needs the
stream view of the file — C1's third part — and 2496-B01 needs qualified names built from parent
links (A1744). Both are left, in that order, to the next round of F2.
