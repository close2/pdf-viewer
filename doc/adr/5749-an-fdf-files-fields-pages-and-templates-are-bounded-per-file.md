# 5749 — An FDF file's fields, pages, templates and walk entries are bounded per file

Session 2693. Status: **accepted** and **built**. Context: ISO 32000-2 §12.7.8.3.1 (Tables 246,
249, 251, 252), CLAUDE.md principle 3; review 2496 finding B03, review 2498's R06.
Code: `crates/pdf-model/src/forms_data.rs` (`Budget`, `Counted`, `Reading`, `read_field_tree`,
`read_pages`, `read_template`, `MAX_FIELDS`, `MAX_PAGES`, `MAX_TEMPLATES`),
`crates/pdf-model/src/repair.rs` (`FDF_FIELDS`, `FDF_PAGES`, `FDF_TEMPLATES`),
`crates/pdf-syntax/src/walk.rs` (`Walk::allowance`), `crates/pdf-archive/src/repairs.rs` (`CUTS`).
Tests: `pdf-model` `forms_suite` `hostile_forms::templates_naming_one_fields_array_share_the_files_field_allowance`,
`hostile_forms::a_field_past_the_files_allowance_is_named`.

## Context

`read_fields` stopped at `MAX_FIELDS` per call and each template's `/Fields` tree was a fresh
call with a fresh walk. Up to 4096 pages each named up to 4096 templates, and every template may
name one `/Fields` array by reference, so the bounds multiplied: 2^40 fields from a few megabytes.
The stop at `MAX_FIELDS` and the `take(MAX_PAGES)` cuts were silent.

## Decision

1. **The allowances of the outermost FDF file are one `Budget`**, the one `/EmbeddedFDFs` was
   already read under (ADR 1185's nesting): fields listed (`MAX_FIELDS`, 2^16), field dictionaries
   entered by the `/Fields` walks (`WALK_ENTRIES`, handed from walk to walk through
   `Walk::allowance`), Table 251 pages (4096) and Table 252 templates (2^16, sixteen a page). The
   unit an attacker repeats is a reference to one array, and only a bound per file is not
   multiplied by it. The depth bound stays per tree: it is a fact about one tree's shape.
2. **Each is a `Counted`**: its first refusal is recorded on the file's channel and named on
   `FormsData::owed` by the bound's own sentence, and every charge after it is refused, so the
   reading after a cut is not piecemeal. The four classes are in `pdf-archive`'s `CUTS`.

## Consequences

- A file is read up to the first allowance it exhausts, in document order: `/Fields`, then
  `/Pages`, then the embedded files. A template after the fields allowance lists no fields.
- `xfdf.rs` keeps its own per-document `MAX_FIELDS` stop, which already speaks.
