# 2337 — A saved fill writes its own appearance object, a reset keeps its siblings' values, and a FreeText reads its own table

A fix round in the worktree `pdf-viewer-audit` on branch `round-2337`, answering review 2332
(`doc/reviews/2332-annotations-and-forms-audit.md`) findings M01 to M05. Each finding's test was
written first and seen to fail on the unchanged tree, and every save test reads the saved file back.

- **M01 (high).** A saved text or choice fill, and a retyped `FreeText` note, wrote the regenerated
  stream under the producer's `/N` object number, so a stream two widgets shared drew one field's
  value in both. Both writers now allocate a new object and write the `/AP` onto the annotation
  itself (ADR 3953). Tests: `saved_appearance_objects_audit::a_saved_value_does_not_rewrite_*` and
  `a_retyped_free_text_does_not_rewrite_*`.
- **M03 (low).** A stored `/R` or `/D` kept the old value. Each is now regenerated from its own
  stream as the viewer draws it, and removed (defaulting to `/N`, Table 170) where it cannot be
  (ADR 3954). Test: `a_saved_value_leaves_no_stale_down_or_rollover_appearance`.
- **M02 (medium).** A reset of one field with no `/DV` removed the ancestor's `/V` that its
  siblings inherit. The removal now waits for the pass's end. Then each sibling the reset did not
  write, and no edit or import restates, gets the ancestor's value on its own dictionary
  (`keep_inherited`, §12.7.6.3's "selected" fields). Tests: `a_reset_of_one_field_keeps_*`, and the
  control `a_reset_of_the_parent_clears_every_field_below_it`.
- **M04 (medium).** `free_text_layout` reads only the note's `/Q` (Table 177, default 0). A note
  without `/DA` still takes the form's, and that is now recorded as the new repair class
  `model/free-text-default-appearance-from-form`, which `pdf-archive` maps to section 5.1 (ADR 3955).
  Tests: `free_text_own_table_audit`.
- **M05 (low).** A line break inside a list box label is drawn as a space, so each option keeps
  one row (ADR 3956, a documented choice). Test:
  `variable_text::a_list_box_label_with_a_line_break_keeps_one_row`.
- **Left.** M06, the auto-size floor of a long list box, is in `variable_text.rs`, which round
  2330 had open. A text widget with no stored `/N` whose constructed appearance draws nothing
  still keeps a stale `/R` or `/D`.

Ledger rows 7.5.6, 12.5.5, 12.5.6.6, 12.7.4.3, 12.7.5.4 and 12.7.6.3 were `implemented` before and
after. No owner question was needed.

**Gates.** Over `-p pdf-model -p pdf-archive -p viewer-core -p conformance`: `cargo fmt --check`
exit 0; clippy `-D warnings --all-targets` exit 0; `cargo build -p pdf-sandbox --bins` exit 0;
nextest `--lib --bins --tests` 4795 run, 4794 passed, the one failure (`records`) this record's
unfilled paragraph, then filled; `expected-failures-current.json` is empty; `cargo test -p conformance` exit 0; rustdoc
`--document-private-items` of `pdf-model` and `pdf-archive` exit 0; `fuzz` `cargo check --bins` exit
0; `state.sh --round 2337 launch` exit 0, 37 figures banded, 0 outside. Turn not run: the
page path changed only for a FreeText note without `/Q` or `/DA` and a list box label with a break.
