# 6119 — An import's matched values are priced before they are copied

Session 2739. Status: **accepted** and **built**. Context: ISO 32000-2 §12.7.8.3.2, Table 249;
CLAUDE.md principle 3; review 2496 finding B13, review 2498 R06 and construction C6 (ADR 4394);
ADR 5749 (B03's allowance per outermost FDF file). Code: `crates/pdf-model/src/forms_data.rs`
(`MAX_MATCHED_BYTES`, `match_to_document`, `held_bytes`, `Matched`), `repair.rs`
(`FDF_MATCHED_BYTES`), `view/fields.rs` (`import_fields`). Tests: `pdf-model` `forms_suite`
`hostile_forms::fields_of_one_name_matched_to_many_widgets_are_priced_before_they_are_copied` and
its control `a_field_matched_to_each_of_its_widgets_is_imported`.

## Context

§12.7.8.3.2 matches an FDF field to the target's field of the same fully qualified name, and
`match_fields` pushes one `Import` per widget of that name, each copying the field's `/Opt`
strings and `/RV` text. ADR 5749 bounds an FDF file's fields (2^16) and its text (16 MiB), both per
file, and neither bounds the product with the document's widgets: one name stated 65 536 times
with a long `/Opt`, met by a field of a thousand widgets, is 6.5×10^7 copies. Plant on the old
matching: 2048 fields named `x` sharing a `/Opt` of 64 strings, met by 64 widgets (760 MB of
pairs), aborted the test's child at its 256 MiB counted ceiling.

## Decision

1. **The match is priced before a pair is built**: for each field, the widgets of its name times
   what its `Import` holds beyond what it shares (`held_bytes`: the import, its `/Opt` strings,
   its `/RV`; `/V`, `/AP`, `/MK` and actions are `Arc`-shared values).
2. **The price is asked of an `Allowance` of `MAX_MATCHED_BYTES`** (64 MiB, four times the text one
   file decodes; a choice of this program's), scoped to one outermost FDF file, the unit B03's
   allowance already has.
3. **Past it, no field value of the file is imported**, and `Imported::refused` says so with the
   bound's name and figures. Half a form's values is no statement the file made. Templates and
   annotations keep their own bounds and proceed.
4. **The cut is said on the import's outcome, not recorded on the target document's channel.** That
   channel is the target's "not fully read", which `pdf-archive` maps to PDF/A rows, and the
   target was read whole; what was refused is the second file's import.

## Consequences

- `match_to_document` returns `Matched` (a public type change; fuzz checked).
- Same-named fields are still matched in turn, and the last one's import stands at each widget,
  as before. Whether one file's same-named fields should compose entry by entry (ADR 3965's reading
  applied within a file) is not decided here.
