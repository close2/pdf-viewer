# 6110 — The save writes a template page an import added

Session 2738. Status: **accepted**. Partly supersedes ADR 2154 (the save writes no appended page).
Context: ISO 32000-2 §12.7.8.3.3 (Tables 251–253), §7.5.6, §7.7.3.2 (Table 30), §7.7.3.4,
§7.3.8.1, §12.7.7; ADRs 0860, 1070, 1223, 1239, 2862; round 2736's costing.
Code: `crates/pdf-model/src/page_tree_edit.rs` (new), `crates/pdf-model/src/view/writing.rs`
(`write_appended_pages`, `named_page_written`), `crates/pdf-model/src/view.rs`
(`Written::appended_without`), `crates/pdf-transform/src/update.rs`,
`crates/viewer-core/src/viewer/editing.rs`.
Test: `crates/pdf-model/tests/forms_data.rs` (three save tests), `page_tree_edit.rs`'s unit tests.

## The decision

Table 252's `/TRef` names "new pages that shall be added to the target document". The import showed
such a page after the document's own and the save left it out, counting it. The save now writes it:

- **One splice, moved down.** `pdf_transform::update`'s `kids_of`, `ancestry`, `node_with`,
  `count_of` and `splice_into_tree` are `pdf_model::page_tree_edit`, which `ViewState::save` can
  call and `pdf_transform`'s insertion now calls. `count_of` counts a node with no `/Count` with
  `crate::page`'s own walk, so the restated copy of it (`leaves_under`, its two bounds and its
  tests) is gone: the number written is the reader's by construction rather than by agreement.
  ADR 5679's charge for every entry is tested in `hostile_budgets.rs`.
- **Where**: after the document's last page, in the node that holds it, `/Count` raised up the
  chain. Nothing is written where that page's `/Parent` chain does not end at the catalog's
  `/Pages` or its parent does not list it; `Written::unwritten_pages` counts those pages.
- **What**: a page of this document is its own dictionary, `/Type` `Page` (a `/Templates` page
  says `Template`, §12.7.7, and stays one), with `/Resources`, `/MediaBox`, `/CropBox` and `/Rotate`
  taken from its old ancestors where it states none (§7.7.3.4), its `/Contents` the same streams. A
  page of another file is the import's carried copy, its font subsets named (ADR 2862) and its
  direct streams numbered (§7.3.8.1, `promote_streams`). Every mark is the producer's.
- **Left out, named** on `Written::appended_without`: a named page's `/Annots` — Table 166's `/P`
  names one page, and the template's widgets are fields whose names Table 252's `/Rename` decides —
  and its `/StructParents` and `/B`, which index structures naming the page it came from.

## The cost

Carrying the widgets is the renaming ADR 1070 departs on: a field dictionary and widgets under each
new name, and an algorithm the clause's NOTE leaves open. Round 2736 priced that at two to three
times this change. `viewer-core`'s `fdf_pages_import_audit.rs` (an owner audit file, not edited)
still says in a comment that ADR 2154's save writes no appended page.
