# 3968 — This program's export and its import are inverses

Session 2349. Status: **accepted**. Context: review 2343 findings C03 and C04; ISO 32000-2
§12.7.5.4, Table 230, §12.7.6.2, §12.7.8.3.2.

A submission exports a value in the terms two clauses give it. §12.7.5.4: an `/Opt` pair's first
element is "the export value that shall be used when exporting interactive form field data from the
document", while `/V` names the option's text. Table 230: a toggling button's `/Opt` entry "shall be
a text string representing the on state of the corresponding widget annotation", and the button
that is on is exported by it. The import read neither back: a list box exported as `(e2)` selected
nothing on return and saved `/V (e2)`; a radio set exported as `(Yes)` looked for a state `/Yes`,
found none, drew every button off and saved `/V /Yes`.

The import now reads the value back through the inverse of each clause before it is stored
(`view::fields::in_the_fields_terms`): for a choice field, a string that is an option's export value
becomes that option's text, and any other string is left as stated, so a file stating the text
reads as before; for a check box or radio button, a text string equal to the `/Opt` entry at a
widget's position among the field's widgets — the same table and order the export counts — becomes
that widget's on state's name. A name is already a state and is not mapped.

**Cost**: an export value is matched before a label. A file stating a label that is also another
option's export value is read as the second option; this is the order that makes the round trip an
identity, since this program's own export writes export values.

Tests: `forms_data::a_choice_exported_and_imported_selects_the_same_option`,
`a_radio_group_with_opt_survives_export_and_import`.
