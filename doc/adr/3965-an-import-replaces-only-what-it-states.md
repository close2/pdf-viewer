# 3965 — An import replaces only what it states

Session 2349. Status: **accepted**. Supersedes ADR 2816 section 6 (and ADR 0090's removal as it
qualified it). Context: review 2343 finding C01; ISO 32000-2 §12.7.8.3.2, Table 249, §7.3.9; XFDF 3.0
`field` and `value`.

§12.7.8.3.2: "importing a field causes the values of the entries in the FDF field dictionary to
replace those of the corresponding entries in the field with the same fully qualified name in the
target document." Table 249 makes `/V` optional. ADR 2816 section 6 read the pair as a silence and
chose removal, so an FDF field that only set `/SetFf`, only gave a push-button `/AP` or only
replaced a choice's `/Opt` erased the value and what the person had typed. The sentence is not
silent: what is replaced is the *values of the entries in the FDF field dictionary*, and an entry
the dictionary does not hold has no value to replace with. XFDF 3.0 says the same thing in its own
terms: `field`'s content model is `( field* | value* | (value? & value-richtext?) )`, and `value`
"corresponds to the V key in the FDF field dictionary" — a `<field/>` states no `/V`, and
"Signature fields do not export a value", so a signature exported to XFDF would otherwise clear
itself on the way back.

Review 1983's decision `0090.absent_fdf_v_means_remove_target_v` reached the first half of this:
the sentence "does not expressly establish that an omitted V is a delete instruction", and the
choice was to be decided and recorded. It is decided here for the per-entry reading, which is the
one the sentence's own words name, and it is recorded as that reading rather than as a proof that
no other could be argued.

So `Import::value: None` leaves the target's value standing, under the import's other entries:

- a person's entry stays in the log above the import, and the import's flags apply under it
  (`FieldValue::Edited` carries them, and `set_field`'s read-only test reads them);
- an earlier import's value and `/RV` stand, and its flags, `/IF`, `/AP` and actions stand
  wherever the later import does not state the entry (`FlagChange::then` composes two flag changes
  into one, proved over every shape and three bits);
- a reset's `/DV` is taken into the import, a `null` where there is none (§12.7.6.3 "its V entry
  shall be removed"; §7.3.9 makes `null` the same as absent);
- otherwise the file's `/V`, which a save leaves as it is.

**Cost, as ADR 2816 section 6 priced the other side.** Table 240's `IncludeNoValueFields` writes a
field with no value "by name only, with no associated value"; re-imported into a form that has
since been filled, that field keeps its filling rather than being emptied. An FDF file empties a
field by stating the empty value, `/V ()`. `/V null` is no statement, by §7.3.9.

Tests: `forms_data::an_fdf_field_with_only_setff_leaves_the_value_standing`,
`a_typed_value_survives_an_import_that_states_no_value`, `an_appearance_only_import_keeps_the_value`,
`a_valueless_import_keeps_an_earlier_import_and_a_reset`, `an_empty_value_is_the_import_that_empties_a_field`,
`an_xfdf_field_with_no_value_keeps_the_target_value`; `xfdf::tests::a_field_with_no_value_states_none_and_replaces_none`;
`forms_data::tests::two_flag_changes_compose_into_one`.
