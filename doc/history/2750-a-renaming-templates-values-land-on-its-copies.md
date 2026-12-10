# 2750 — A renaming template's values land on its copies

2026-12-10, `pdf-viewer-lane3`, `round-2750` on main `5e97141e3`; ADR 6205.

- **The mapping** (§12.7.8.3.3, Table 252). `/Fields` describes "the root fields that shall be
  imported" from the template it sits beside. Under `/Rename true` those are the renamed copies,
  never the document's field whose name conflicted (derived). The FDF names them by the template's
  names, since "the Rename flag does not define a renaming algorithm". Matching on the template
  page's own widgets by those names is the **choice** the clause leaves open.
- **Built** (ADR 6205). One route, keyed by the appended page. The import keeps each statement on
  that page's `ServedTemplate::values`, made by `in_the_widgets_terms`, which document imports use
  too. The screen: `Page::appended`, set by `ViewState::appended_page` (viewer-core now calls it),
  and `ViewState::annotation_on`, which the interpreter asks. A template appended twice is one
  widget drawn twice, and the page says whose value shows. The save: `write_copied_values`
  writes `/V`, `/RV`, `/Ff`, `/F` and the FDF's `/AP` or §12.7.4.3's stream onto the copies.
  Named, not applied: a name the template lacks, `/Opt`, an `/APRef` into a second file, and a
  second file's template, which brings no annotations (ADR 1239).
- **Tests** (`forms_data.rs`). Two failed first (`scratch/agent/r2750/failing-first.log`): the
  copy's value saved, and a template appended twice keeping each page's value on screen and in the
  file. The second failed to compile on `appended_page`, and its save half failed when run alone.
  The third, a name the template lacks, is a control that passed before and after. The fixture's
  template widget gained a `/DA`, without which no imported value is laid out.
- **Ledger**: §12.7.8.3.3 `departed` → `implemented`. `/StructParents`, `/StructParent` and `/B`
  stay named on `appended_without`. They are not a departure: §14.7's tree is another clause's,
  and §12.7.7 says a template page "shall have no Parent or B entry".
- **Owner audit file not edited**: `fdf_template_fields_audit.rs`'s `true` test still passes. Its
  template holds no `duplicate` field, so the entry is refused by name. Its doc comment still
  calls this "a reported implementation departure", which is the owner's to reword.
- **Teaching**: `how-a-form-field-is-filled.md` Stage 6 gained the sentence on the copies' values.
  Re-read and restamped, unchanged: that walk's Stages 1, 3–6 and whole walk; the page walk's
  Stages 2, 3 and whole walk; the glyph walk's Stage 3 and whole walk.

**Gates.** `final.sh` (`-p pdf-model -p viewer-core`, plus the Windows lint and fuzz for `Page`'s new
field) twice. Run 1: the disk filled (os error 28), so clippy, bins, nextest and rustdoc were 101,
and conformance was 100 on an unmarked `/F` default and on this paragraph. The default was marked.
Run 2 on the final source: fmt 0, clippy 0, bins 0, nextest 0 (4296 passed), rustdoc 0, conformance
100 on this paragraph alone, Windows lint 0, fuzz 0. Audit difference: 0 failed against 0 expected.

**Left**: per-copy `/Opt` and `/APRef` into a second file, both named; the owner's rewording of
`fdf_template_fields_audit.rs`'s comment.
