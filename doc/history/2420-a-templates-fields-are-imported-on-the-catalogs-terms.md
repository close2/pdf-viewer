# 2420 — A template's fields are imported on the catalog's terms

A fix round on main at `11ad25443`, in the worktree `pdf-viewer-lane3`, taking review 2387's
finding Y08 on ISO 32000-2 §12.7.8.3.2 and Table 252: review 2343's C01, C03 and C04 had been
fixed in `ViewState::import_fields` only, and the two loops that import a template's `/Fields`
each kept a copy of the old loop. ADR 4115 records the decision.

- **Tests first.** Three tests in `crates/pdf-model/tests/forms_data.rs`, run against the unfixed
  tree and seen to fail: `a_flags_only_template_field_keeps_a_reset` (drew `stored`, not the `/DV`
  `factory`), `a_valueless_template_field_keeps_an_earlier_import` (drew `stored`, not the earlier
  import's `imported`) and `a_template_fields_export_value_selects_its_option` (`/V (e2)` against
  `/Opt [[(e1) (One)] [(e2) (Two)]]` selected nothing, not option 1). All three pass after.
  `form_with_export_values`'s objects became the const `EXPORT_VALUES_FORM` so the third can add a
  template page to them.
- **One function.** `ViewState::import_matched` (`view/fields.rs`) is `import_fields`' loop moved
  whole: earlier imports kept, the statements a valued import replaces forgotten, the value read in
  the field's terms, `/MaxLen`, `/APRef`, Table 249's `/Opt`, and `under_the_import`. The catalog's
  `/Fields`, `append_templates` and `template_fields` (`view/pages.rs`) call it; neither template
  loop remains. A template's field now also takes Table 249's `/Opt`, which the copies dropped.
- **Ledger.** §12.7.8.3.3 stays `departed` (on `/Rename` `true` only); its note names
  `import_matched` and its test list carries the three tests. §12.7.8.3.2 stays `implemented`.

**Gates.** fmt 0 over `-p pdf-model -p viewer-core -p viewer-host -p viewer-confined -p pdf-archive
-p pdf-transform` (pdf-model and the dependents that call the import, with the usual two); clippy
`-D warnings --all-targets` over the same set first 101 on a new test comment that clippy read as a
list item, rewrapped, then 0; `pdf-sandbox --bins` 0; nextest `--lib --bins --tests` under `xvfb-run
-a` 0 (6599 passed), failures equal to `expected-failures-current.json`'s (none); rustdoc `-D
warnings --document-private-items` of `pdf-model` 0; `cargo test -p conformance` 0 (re-run with this
record added); `tools/state.sh --round 2420 launch` 0, 37 figures banded and 0 outside. No public
type changed, so no fuzz check is owed.
