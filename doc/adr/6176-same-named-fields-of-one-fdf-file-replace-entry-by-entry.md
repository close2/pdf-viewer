# 6176 — Same-named fields of one FDF file replace entry by entry

Session 2746. Status: **accepted** and **built**. Context: ISO 32000-2 §12.7.8.3.2, Table 249;
ADR 3965 (an import replaces only what it states); ADR 6119, which left the question. Code:
`crates/pdf-model/src/view/fields.rs` (`import_matched`). Test: `pdf-model` `forms_suite`
`forms_data::two_fields_of_one_name_in_one_file_replace_entry_by_entry`.

## Context

ADR 3965 read §12.7.8.3.2 — "importing a field causes the values of the entries in the FDF field
dictionary to replace those of the corresponding entries in the field with the same fully
qualified name in the target document" — as a replacement of what each dictionary states, and
built it across imports. Within one file, `import_matched` stood every pair over the import that
held before the file, so a second dictionary of one name replaced the first whole: `/V (a)` then
`/SetFf 1` left no value.

## Decision

**It is the clause's reading, not a choice.** The sentence's subject is one FDF field dictionary;
two dictionaries of one name are two such replacements, and nothing in §12.7.8.3 makes a file's
dictionaries one statement. So each pair stands over the import the previous pair left, in the
file's order (the order matching already keeps), and only an entry both state is decided by order.

## Consequences

- No question is asked: order decides only between two statements of one entry, as it did.
