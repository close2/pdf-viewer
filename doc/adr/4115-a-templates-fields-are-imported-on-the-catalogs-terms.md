# 4115 — A template's fields are imported on the catalog's terms

Session 2420. Status: **accepted**. Extends ADRs 3965 and 3968 to Table 252. Context: review 2387
finding Y08 (review 2343's C01, C03 and C04 fixed for one of three routes); ISO 32000-2 §12.7.8.3.2,
Table 246, Table 249, Table 252, §12.7.5.4.

Table 252's `/Fields` is "(Optional) An array of references to FDF field dictionaries (see "Table
249 - Entries in an FDF field dictionary") describing the root fields that shall be imported (those
with no ancestors in the field hierarchy)." The dictionaries are Table 249's, the same ones the FDF
catalog's `/Fields` holds, and §12.7.8.3.2's one sentence — "importing a field causes the values of
the entries in the FDF field dictionary to replace those of the corresponding entries in the field
with the same fully qualified name in the target document" — names no exception for the route a
dictionary arrived by. So a template's field is imported by exactly the rule a catalog field is.

ADRs 3965 and 3968 decided that rule — replace what the dictionary states and nothing else; read an
export value or a check box's `/Opt` string back in the field's own terms — and the code applied it
in `ViewState::import_fields` alone. The two template loops (`append_templates` for a template of
this document, `template_fields` for one a host supplied from Table 253's `/F`) each copied the old
loop: the import replaced the widget's whole earlier import and cancelled a reset whatever it stated.
A flags-only template field therefore erased a reset's `/DV` and an earlier import's value, and a
template `/V (e2)` against `/Opt [[(e1) (One)] [(e2) (Two)]]` selected nothing.

**Decision.** One function, `ViewState::import_matched` in `view/fields.rs`, imports a set of
matched FDF field dictionaries: it keeps each widget's earlier import, forgets the statements an
import with a value replaces, maps the value into the field's terms, holds it to `/MaxLen`, resolves
`/APRef`, states Table 249's `/Opt`, and stands the import over what was there. The catalog's
`/Fields` and both template routes call it; none keeps a loop of its own. A template's fields also
take Table 249's `/Opt` now, which the copied loops had dropped.

**Cost.** None beyond the shared function's one more parameter list. The order is unchanged: a
template's fields are imported after the catalog's, so within one FDF file a template field stands
over a catalog field of the same name where it states the entry — though Table 246's `/Fields`
"and the Pages entry shall not both be present", so a conforming file has only one of the two.

Tests: `crates/pdf-model/tests/forms_data.rs`'s `a_flags_only_template_field_keeps_a_reset`,
`a_valueless_template_field_keeps_an_earlier_import` and
`a_template_fields_export_value_selects_its_option`.
