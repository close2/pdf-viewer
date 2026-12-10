# 5751 — Page label prefixes share one text allowance, and the archive's script tree records its cut

Session 2693. Status: **accepted** and **built**. Context: ISO 32000-2 §7.9.6, §12.4.2 (Table
161's `/P`), CLAUDE.md principle 3; review 2497 finding D05 (its remainder after ADR 5689).
Code: `crates/pdf-model/src/page_label.rs` (`PageLabels::read`, `prefix`),
`crates/pdf-model/src/repair.rs` (`DISPLAYED_TEXT_BYTES`'s counted unit),
`crates/pdf-archive/src/table/interaction.rs` (`push_document_scripts`).
Tests: `pdf-model` `syntax_suite` `hostile_host_reads::page_label_ranges_naming_one_long_prefix_are_cut_by_name`;
`pdf-archive` `table::interaction::tests::a_script_tree_past_the_walks_bound_records_its_cut`.

## Context

ADR 5689 bounded the tree walk and left two things: `PageLabels::read` decoded each range's `/P`
separately, so 65 536 ranges naming one 64 KiB string were 4 GiB at open, before page one; and
the callers in `pdf-transform` and `pdf-archive` took the bare walk, which drops its cut.

## Decision

1. **The prefixes of one document's labels are one read under ADR 4455's `DisplayedText`**: a
   prefix is text decoded for a person to read, which is that allowance's subject, and its figure
   (2^24 stored bytes, charged before the decode) is past any document's labels. A range past it,
   and every one after it, is read with no prefix, and the cut is recorded on the channel.
2. **`pdf-archive`'s document `/JavaScript` walk takes `name_entries_within`** and records the
   cut, so a verdict over a tree cut short reads "not fully read" (ADR 4397).

## Consequences

- The three bare callers in `pdf-transform` (`merge.rs`, `update/structure.rs`,
  `archive/actions.rs`) still record nothing. That crate was another round's to change while this
  one ran; the move is the same three lines each and is left in the queue.
