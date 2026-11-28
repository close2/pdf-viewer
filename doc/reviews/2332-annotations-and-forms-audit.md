# 2332 — Annotation and form appearances audited against clause 12

A read-only round over main at `780363e65`; worked in the worktree `pdf-viewer-audit4`. It read
`pdf-model`'s annotation and form code against ISO 32000-2 §12.5.3, §12.5.5, §12.5.6, §12.7.4.3,
§12.7.5 and §12.7.6.3, and its save against §7.5.6. The areas were: synthesised appearances,
variable text, button and choice states, field filling and calculation, the reset, and the
incremental update a fill writes. The findings are in
[`2332-annotations-and-forms-audit/findings.json`](2332-annotations-and-forms-audit/findings.json),
in review 2038's schema: **6 findings, 1 high, 2 medium, 3 low** (one of the low ones is a
documented choice judged against its own argument). Nothing was built and nothing was fixed.

Earlier work was checked so that none of it is filed again: review 2148 (§12.7), review 2175
(§12.5), review 2194's silent repairs, and reviews 2307 to 2327. Their findings on this code are
2307-S15, 2311-T09/T10, 2316-R02, 2318-X04/X10, 2321-W13/W48/W51, 2324-D02 and 2325-Y10.
Restrictions around filling (Table 227 bit 1, LockedContents, DocMDP, field locks) are 2316's and
2175-B03/B04's, and nothing here repeats them.

## Method

The clauses were read first in `doc/md/`: Table 177's FreeText rows, §12.7.4.3, and the choice
field text of §12.7.5.4. On §12.7.5.4 the question was whether /V holds the export value or the
displayed name, and the clause's parenthesis answers it: the name. Then the code was read by
range: `variable_text.rs` (`lay_out`, `Stack`, `Room`, `auto_size`, `write_lines`, `comb`,
`hard_lines`, `Quadding`); `appearance.rs` (`widget`, `field_text`, `list_box_options`,
`regenerate`, `spliced`, `for_saving`, `toggling_states`, `Field::read`, `is_on`, `text_markup`,
`line`, `square_or_circle`, `free_text`, `callout`, `free_text_layout`); `annotation.rs`'s
`displayed`; `view/writing.rs` (`save`, `write_resets`, `write_imported_values`,
`write_retypings`, `write_imported_appearances`, `write_state`, `write_appearance`,
`write_states`, `form_stream`, `holder`, `value_owner`, `withdrawn_usage_rights`,
`write_added_appearance`, `write_retyped_appearance`, `state_default_font`, `owe_appearances`);
`view/fields.rs`'s `set_field`, `admitted` and `held_to_max_len`; the calculation walk; and
`write.rs`'s `incremental_update_extending`. For each point in the brief the code's answer was set
beside the clause, and where the code argued a choice the argument was read before anything was
filed.

## What holds

- **Variable text is laid out as §12.7.4.3 asks, and where the clause leaves a choice it is
  named.** /DA's font, size, colour and TL are read; size 0 searches for the largest size that
  fits. Quadding is per line. Comb takes Table 231's conditions: Multiline, Password and
  FileSelect clear, /MaxLen present and positive. The regenerated stream replaces exactly the
  `/Tx BMC … EMC` run, with nesting counted. The line height, the auto-size rule, the list-box
  highlight (`Owed::ListBoxSelection`) and the callout's colour and width are each stated as a
  choice in the code with the clause that leaves it open.
- **/MaxLen follows A834.** `held_to_max_len` cuts a typed, scripted or imported text value in
  the model, and the comb and the script's `charLimit` read the same entry.
- **Button states follow §12.7.5.2.** The host's `toggling` applies NoToggleToOff to radio
  buttons only. A selected radio button names its own widget, so the one under the pointer goes
  on. The save writes /V as a name and /AS only where the widget holds that state. A
  reconstructed button gets new stream numbers, with the shared-Off-stream argument written down.
- **Choice /V is the displayed name**, as §12.7.5.4's parenthesis says, and /I breaks a tie only
  between equal labels.
- **Table 167 is read as printed.** Hidden, NoView and ToggleNoView use one exclusive-or, and
  Print has its 'unless no appearance streams' half. Invisible applies to non-standard subtypes
  only.
- **The synthesised markup shapes are argued from their tables.** /LL's sign is ADR 2818's.
  /LLE and /LLO go the directions §12.5.6.7 states. Text markup takes either vertex order,
  square and circle apply /RD and the border inset, and the bevelled and inset borders take
  twice the width.
- **The incremental update keeps the producer's bytes.** It appends to the original, refuses a
  recovered file and an encryption it cannot apply, chains `/Prev` to the old `startxref` in the
  section kind the file already uses, and withholds a Password field's value (Table 231 bit 14).
  /UR3 is withdrawn only where the rights do not cover what was done. Where an appearance could
  not be written, the save sets NeedAppearances, as Table 224 requires of a writer.
- **The calculation order is Table 224's /CO**, run after an edit, an import and a reset, held
  to a time budget, and never over a field being typed into.

## Findings, by fix group

**G1 — the save's appearance objects (M01, M03).** M01 is the most serious. Saving a filled text
or choice field writes the regenerated stream back under the producer's /N object number, and
so does retyping a FreeText note. Where that object is shared, every other widget that draws it
shows this field's value in the written file. `write_states` already refuses exactly this for
buttons, and says why. M03 is the smaller half of the same write: a producer's /R and /D streams
are kept, and they still show the old value on hover and press in any reader that draws them.
`write_states` makes that argument for buttons too.

**G2 — reset and the inherited value (M02).** A reset that reaches one field with no /DV
removes /V from the nonterminal ancestor it inherits from. Sibling fields that the action did not
reach lose their value in the file, while the view still shows it.

**G3 — free text reads its own table (M04).** A FreeText note without /Q takes the AcroForm's
/Q, so it is drawn centred or right-aligned where Table 177's default is left. Without /DA it
takes the AcroForm's /DA silently, where Table 177 makes the annotation's /DA required.

**G4 — list box rows (M05, M06).** An /Opt label holding a line break takes two rows and moves
the highlight off its option (M05). The documented auto-size rule fits every option from /TI
onward into the box, so a long list is drawn at one point (M06). That is a choice judged against
its own argument; it is not a disagreement with the clause.

## Suggested order

G1, G2, G3, G4. G1 writes wrong marks into a file other readers will show. G2 loses a value the
person saw. G3 is wrong pixels with a clause-stated default. G4 is two narrow layout cases.

## Not read

`push_button_icon` beyond its /IF and /TP readers; `rich_text` layout; `forms_data.rs`, the
XFDF/FDF import and export; the XFA half (2318's); `view/script_*` beyond the calculation walk;
`variable_text`'s font resolution and subset naming (2307-S15's area); hit testing (2175's); and
`write.rs`'s cross-reference writers past their entry point (2326 audited them). No corpus file
was rendered and no test was run.
