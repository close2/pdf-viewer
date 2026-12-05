# 2553 — A field's qualified name is a link to its parent's, so a deep tree costs what the file holds

2026-12-05, worked in the worktree `pdf-viewer-lane5`, on branch `round-2553` at `0625d10a5`.
Review 2496's B01 under the owner's A1744 (option 2), from round 2545's handed-over design.

- The witness first: `pdf-model` `tests/hostile_forms.rs`,
  `a_deep_chain_of_long_partial_names_is_one_link_per_field` — 4096 fields, each `/T 3 0 R` (one
  64 KiB string), each `/Kids` its next field and a widget with no `/T` — under the counted
  allocator: `view::widgets_by_field_name` within 64 MiB and one second of processor time. On main
  the child was refused a 2.7 MB allocation at the 64 MiB ceiling (the name at depth 41) and died
  of `SIGABRT`; the whole table would have held about 512 GiB. Now it peaks at 7.8 MB in 0.11 s.
- ADR 4657: `view::QualifiedName` (a parent link and an `Arc<str>` partial; `FieldName` was taken by
  §14.9.3's pair) ordered and compared as the joined text, and `view::FieldTable`, sorted and merged
  once, in place of `BTreeMap<String, Vec<ObjectId>>`. A `/T` string is decoded once per walk.
  §12.7.4.2's ledger row stays `implemented`, with the new file, the unit test and the witness.
- Consumers: the pass-through parameters in `submission`, `forms_data`, `view/{actions, fields,
  pages, script_sites}` and `view/scripts/{calculation, commit, edits, events, form, queries}`;
  text made where a caller needs it (a host's control, a script's event, an XFA hand-off, a
  submission, a report). The find-a-widget scans in `view/fields.rs`, `scripts/{form, state}.rs`,
  viewer-core's `editing.rs` (its own copy deleted) and pdf-transform's archive report became
  `view::field_of_widget`; `submission.rs`, `script_sites.rs` and `scripts/keystroke.rs`, which
  hold a narrower table, use `FieldTable::field_of`. `AFSimple_Calculate`'s descendants are
  `FieldTable::below`. The script realm's told names are `QualifiedName`s.
- Tests edited, types only and no expected value: `form.rs` (two key lists as `String`s),
  `forms_data.rs` (two tables built by `collect`), `view.rs` (one name made text to count its
  letters), `tests/forms_values_spec_audit.rs`, `tests/xfa_datasets.rs` and
  `tests/script_corpus.rs` (keys as text). Every forms test passes.

**Gates.** fmt (exit 0) and clippy `-D warnings --all-targets` (exit 0) over pdf-model,
viewer-core, pdf-transform, pdf-script, pdf-script-worker, viewer-host and pdf-formcalc;
`platform-check.sh --lint x86_64-pc-windows-gnu` exit 0; nextest `-j 8 --lib --bins --tests` of
those seven, 6436 passed and 0 failed, which is `expected-failures-current.json`'s empty list;
rustdoc `-D warnings --document-private-items` exit 0; fuzz `cargo check --bins` exit 0;
`cargo test -p conformance` exit 0; `state.sh launch` exit 101 on one figure, `PDF20_AN001-BPC`'s
coarse `peak_anon_mib` 6.586 against 6.500. Its total, 18.9 MiB, is main's in rounds 2533 and 2535;
the device's own share read 12.3 MiB against their 12.8 and 13.2, and the counted heap of the open
and page one is 16.495 MiB against 16.502 there, so the miss is the device's subtraction.

- Left: `form::fields` still makes each widget's name as text for `FormField::name`, so a page of
  4096 such widgets is quadratic there; a `QualifiedName` there changes every host.
