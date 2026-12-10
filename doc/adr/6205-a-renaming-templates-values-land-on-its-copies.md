# 6205 — A renaming template's values land on its copies

Session 2750. Status: **accepted**. Completes ADR 6157 (whose "what stays undone" named this) and
replaces its refusal. Context: ISO 32000-2 §12.7.8.3.3 (Tables 251–253), §12.7.8.3.2, §12.7.4.1,
§12.7.4.2, §12.7.4.3, §12.7.7; ADRs 1239, 2816, 3965, 4115, 6110, 6157.
Code: `crates/pdf-model/src/view/pages.rs` (`values_of_copies`, `ViewState::appended_page`),
`crates/pdf-model/src/view.rs` (`ServedTemplate::values`), `crates/pdf-model/src/page.rs`
(`Page::appended`), `crates/pdf-model/src/view/annotations.rs` (`ViewState::annotation_on`),
`crates/pdf-model/src/content/annotations.rs`, `crates/pdf-model/src/view/fields.rs`
(`in_the_widgets_terms`), `crates/pdf-model/src/view/writing/template_widgets.rs`
(`write_copied_values`), `crates/viewer-core/src/open/pages.rs`.
Tests: `crates/pdf-model/tests/forms_data.rs`, three (two failed first, the third a control;
`scratch/agent/r2750/failing-first.log`).

## What the clause says

Table 252's `/Fields`: "An array of references to FDF field dictionaries … describing the root
fields that shall be imported (those with no ancestors in the field hierarchy)". The entry sits in
the template dictionary, beside the `/TRef` that names the page and the `/Rename` that says what
happens to "fields imported from the template". So the fields it describes are **the fields the
template brings** with this one page. Under `false` those are the template's fields under their own
names, and "[e]ach time the FDF file provides attributes for a given field name, all fields with
that name shall be updated" — which is what an import already does (ADR 0907). Under `true` they are
the renamed copies, and the document's field whose name conflicted is precisely the one the flag
exists to leave alone. That much is derived.

## What the clause leaves open, and the choice

The FDF file names a field by the name the template gives it: "the Rename flag does not define a
renaming algorithm", so no file can name a copy by the name a processor will choose. **A `/Fields`
entry is matched by the template's own fully qualified name against the widgets on the template
page alone**, and its statement applies to that appended page's copy of each matched widget. This is
the only reading under which a renaming template's `/Fields` can mean anything, and it is written as
a choice because the clause never states the mapping in words.

## The decision

- **One route, keyed by the appended page.** The import keeps each statement on the
  `ServedTemplate` of the page it came with, by the template's widget (`ServedTemplate::values`),
  made by `in_the_widgets_terms` — the function the document's own imports go through, so a value
  is in the field's terms (ADR 4115) and held to `/MaxLen` the same way.
- **The screen**: a template appended twice is one dictionary drawn twice, its widgets the same
  objects, so the widget cannot say whose value it shows. `Page::appended` does:
  `ViewState::appended_page` is now the one place an appended page is built (viewer-core calls it),
  and `ViewState::annotation_on(page, id)` puts that page's copy statement over the widget's.
- **The save**: once `carry_annotations` has written the copies, `write_copied_values` writes what
  `write_imported_values` writes for a document field, onto the copies: `/V` and `/RV` on the copy
  of the dictionary `holder` finds, `/Ff` and `/F`, and the appearance — the FDF's `/AP` where it
  gave one, otherwise §12.7.4.3's stream built from the value, on the widget's copy alone. A
  password field's value is withheld by the same predicate.
- **Named, not applied**: a `/Fields` name the template has no widget under; an `/Opt` (this state
  holds options per widget, and the copies share the template's); an `/APRef` into a second file
  (answered by widget after the import). A template of a second file brings no annotations (ADR
  1239), so its `true` values have no copy and stay refused by name.

## What is not a departure

`/StructParents`, an annotation's `/StructParent` and `/B` stay named on `Written::appended_without`.
None of the three is something §12.7.8.3.3 asks for. The structure entries index another clause's
tree (§14.7), and §12.7.7 says a `/Templates` page "shall have no Parent or B entry". §12.7.8.3.3's
row is therefore `implemented`.

## Alternatives

**Applying the values to the template's own fields, as under `false`.** Rejected: that changes the
template, gives every appended copy one value, and contradicts `true`. **Giving the copies object
numbers in the view state at import time, the way an added annotation has one.** Rejected for now:
the copies' names depend on the form as the save finds it (ADR 6157). Keeping the statement by the
template widget and the appended page needs no second numbering of the same objects.
