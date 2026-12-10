# 6157 — A template's widgets are carried under the names `/Rename` decides

Session 2744. Status: **accepted**. Partly supersedes ADR 6110 (a template page is written without
its `/Annots`). Context: ISO 32000-2 §12.7.8.3.3 (Tables 252–254), §12.7.4.1, §12.7.4.2,
§12.5.2 (Table 166), Table 224, §12.7.7, §7.5.6; ADRs 1070, 1239, 2154, 2816, 6110.
Code: `crates/pdf-model/src/view/writing/template_widgets.rs` (new),
`crates/pdf-model/src/view/writing.rs` (`write_appended_pages`), `crates/pdf-model/src/view.rs`
(`ServedTemplate`, `ViewState::served`), `crates/pdf-model/src/view/pages.rs`.
Test: `crates/pdf-model/tests/forms_data.rs`, six save tests (five failed first,
`scratch/agent/r2744/failing-first.log`).

## What the clause says, and what it leaves

Table 252's `/Rename`: "fields imported from the template shall be renamed in the event of name
conflicts with existing fields. If this flag is true , fields with such conflicting names shall be
renamed to guarantee their uniqueness. If false , the fields shall not be renamed; this results in
multiple fields with the same name in the target document." Default `true`.

So the clause fixes **which** fields are renamed (those whose names conflict, and only under
`true`), and **what** the renaming must achieve (uniqueness). It does not fix the name: "the
Rename flag does not define a renaming algorithm", and its NOTE only suggests "prepending a page
number, a template name, and an ordinal number to the field name". The name below is a **choice**.

## The decision

- **The save carries every annotation of a template page** onto the page it writes: a copy per
  annotation, Table 166's `/P` the new page, because an annotation names one page. Every field above
  a widget is copied with it, §12.7.4.1's `/Parent` and `/Kids` joined between the copies; a kid not
  on this page is not carried. Appearance streams are the producer's same objects. A carried root
  field joins Table 224's `/Fields`; a copy of a field in `/CO` follows it there, because the entry
  is required where a field has a `C` action. The copies are of the fields as the save has them, so a
  `/Rename false` import that updated a template field carries the update ("all fields with that
  name shall be updated").
- **A conflict is decided at the root.** Every fully qualified name begins with its root's partial
  name, so a carried root whose name no root of the form has (the form's own, and every copy written
  before it) makes every name below it unique, and one whose name some root has conflicts.
- **The renaming rule (a choice):** a conflicting root's `/T` becomes `P<page>_<template>_<ordinal>_<T>`
  — the appended page's zero-based index (Table 254's numbering), Table 253's `/Name` with periods
  made underscores, the smallest ordinal from 0 that no root has. Underscores, because §12.7.4.2
  forbids a period inside a partial name. A root that states no `/T` is given `P<page>_<template>_<ordinal>`.
- **`false`** writes the copies under their own names: two roots, one name, as the clause says.
- **A layered page** (ADR 2816) carries each template's annotations with that template's flag.

## What stays undone

- **The values a `/Rename true` template's `/Fields` state** are still refused by name: they belong
  on the renamed copies, which exist only in the save, and the import's state is keyed by the
  document's own widgets. Applying them to the template's own field would change the template and
  would give two appended copies one value. §12.7.8.3.3 therefore stays `departed`.
- **`/StructParents`, `/B`, an annotation's `/StructParent`** stay named on
  `Written::appended_without`. Carrying them is not cheap: a structure parent-tree entry and
  element copies for the page's marked content, and a bead copy threaded into an article (§12.4.3).
  §12.7.7 forbids `/B` on a `/Templates` page in any case.

## Alternatives

**Renaming every carried field, conflict or not.** Rejected: the clause renames "in the event of
name conflicts", and a first copy of a template whose fields the form does not list keeps its names.
**Prepending as a hierarchy** (new non-terminal fields `P1` and `blank` above the copy). Rejected: it
adds fields of its own, which could themselves conflict with a root named `P1`.
