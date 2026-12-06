# 2573 — What a printed page holds of its annotations and fields

Session 2573. The owner, on printing: "we have had one viewer (an older pdfium) which just omitted
text of input fields. something like this should never happen". ADR 4337 states the rule each row is
held to: an annotation Table 167 prints is on the paper, or it is named; nothing leaves in silence.

**The route audited.** Every print route takes its page from `viewer_core`'s `Query::PrintPage`
(ADR 4337 point 1): `open::interpret` under `Purpose::Print`, the same `pdf_model::content`
interpretation the screen draws, then `pdf_model::printed::check` (ADR 4340) over its field widgets.
`print-job`'s XPS writer and `print_job::check::text_kept` read back what that page holds
(`viewer-core/tests/print_field_values.rs`'s `read_back`). So a row is decided in `pdf_model`
(`annotation::decided`, `appearance::construct`, `content/annotations.rs`, `printed`) whichever
route prints it.

Legend: **right** — printed as the clause says, with where and the test; **wrong** — a finding;
**named** — refused by name under ADR 4337 point 4, a loss a job counts.
`PM` is `crates/pdf-model/tests/`, `VC` is `crates/viewer-core/tests/`; `printed_annotations` is
`PM/printed_annotations.rs` (this session's, in `annotations_suite`).

## Table 171's subtypes

| case | verdict | where; test |
|---|---|---|
| every subtype with a stored `/N` | right: drawn on paper (§12.5.5), Popup excepted | `printed_annotations::every_subtype_with_a_normal_appearance_reaches_the_paper` |
| Popup | right: never on the page (§12.5.6.14; ADR 4337 Consequences) | `annotation::decided`; same two tests |
| Text, Link (with `/C`), FreeText, Line, Square, Circle, Polygon, PolyLine, Highlight, Underline, Squiggly, StrikeOut, Ink, FileAttachment, Sound, Widget with no `/AP` | right: constructed and drawn | `printed_annotations::every_subtype_with_no_appearance_is_drawn_or_named` |
| Link with no `/AP` and no `/C` | right: nothing, the documented choice of `appearance::link` (Table 166 states no default colour) | `appearance.rs` `link` |
| Caret, Stamp, PrinterMark, TrapNet, Watermark, 3D, Redact, RichMedia with no `/AP` | named | same test; `VC/print_field_values.rs` `a_silent_job_refuses_an_annotation_it_cannot_draw_unless_told_otherwise` |
| Screen with no `/AP` | right: nothing owed (Table 190; erratum cited in `annotation.rs`) | same test; `VC/screen_annotation_audit.rs` `screen_without_ap_is_not_printed_but_stored_normal_ap_is` |
| Movie with no `/AP`, no `/Poster` | right: nothing until it plays (Table 306's default), and paper plays nothing | same test |
| Projection | right: nothing (§12.5.6.24, valid only within a run-time environment) | same test |
| `/FixedPrint` watermark | right: placed against the sheet (§12.5.6.22) | `PM/print_intent.rs` `a_fixed_print_watermark_goes_against_the_sheet_when_the_sheet_is_known` |
| an annotation a person added | right: drawn from the same three functions (`draw_annotations`) | no print test of its own |

## §12.5.3's flags and what hides an annotation

| case | verdict | where; test |
|---|---|---|
| Print set / clear; clear and no appearance stream | right | `PM/print_intent.rs` `table_167s_print_bit_decides_…`, `a_print_flag_that_is_clear_is_ignored_…` |
| Hidden | right: not on paper | `PM/annotation_oc_flags_audit.rs` `annotation_oc_and_flags_both_gate_visibility_for_screen_and_print` |
| NoView with Print (hidden on screen, printed) | right | `VC/printing.rs` `a_no_view_annotation_that_asks_to_be_printed_reaches_the_paper` |
| ToggleNoView | right: no pointer on paper | `PM/annotation_output_flags_spec_audit.rs` `print_ignores_pointer_toggling_…` |
| Invisible on a non-standard subtype | right | `PM/annotation_flags_audit.rs` `invisible_suppresses_unknown_subtype_even_when_print_is_set` |
| ReadOnly (Table 167 bit 7), field ReadOnly and Locked | right: interaction flags, nothing about paper; the annotation flag prints | `PM/annotation_flags_audit.rs` line 145; the field flags have no print test |
| `/OC` on the annotation, `/OC` on its appearance stream, the print usage event | right | `PM/annotation_oc_flags_audit.rs`, `PM/optional_content.rs` `a_print_event_turns_on_the_layer_the_view_event_turned_off` |
| a hide action (§12.6.4.11) | **wrong, fixed**: drawn right, but `annotation::displayed` read only the clearing half, so the print check asked a hidden widget for its value and named a false loss (a silent job refused a correct page) | ADR 4791; `printed_annotations::a_widget_a_hide_action_hid_is_not_asked_for_its_value_on_paper` |

## §12.5.5's appearance selection

| case | verdict | where; test |
|---|---|---|
| `/N` drawn, `/D` and `/R` never on paper | right | `VC/annotation_print_appearance_audit.rs` `public_print_query_uses_normal_after_pointer_press_selected_down` |
| `/AS` selects the state | right | `VC/print_field_values.rs` `a_check_box_prints_the_state_its_value_names`, `a_radio_group_prints_the_kid_its_value_names` |
| `/AS` names no state of a check box's `/N` | named by the check | `a_check_box_whose_on_state_has_no_stream_is_named` |
| `/N` a subdictionary and no `/AS` | named (`no_state`) | `annotation::decided` |

## Fields (§12.7)

| case | verdict | where; test (all `VC/print_field_values.rs` unless said) |
|---|---|---|
| a window that draws its fields in controls (`quorra-gtk`, `quorra-qt`) | **wrong, fixed**: the delegation stayed in force under `Purpose::Print`, so every delegable field printed blank — pdfium 932's defect; the check found each `Missing` and the window said so after spooling | ADR 4790; `a_window_drawing_its_fields_in_controls_prints_their_values` |
| text value, no `/AP` (§12.7.4.3) | right | `a_text_field_with_a_value_and_no_appearance_prints_its_value` |
| `NeedAppearances` over a stale stream | right | `need_appearances_over_a_stale_appearance_prints_the_value` |
| stored value over an empty `Tx` sequence | right, repaired and said | `a_stored_value_over_an_empty_tx_sequence_is_repaired_and_named` |
| comb, multiline, password echo, rich text | right | `a_comb_field_prints_every_character`, `a_multiline_field_prints_every_word`, `a_password_field_prints_its_echo_and_not_its_characters`, `a_rich_text_field_prints_its_value` |
| list box, combo box | right | `a_list_box_prints_its_selection`, `a_combo_box_prints_its_selection` |
| combo box of export/name pairs | right: `/V` is the name (§12.7.5.4) and the name prints | `a_combo_box_of_export_pairs_prints_the_name_it_shows` |
| check box, radio | right | as in §12.5.5 above |
| push button `/MK /CA`, no `/AP` | right: the caption is text on paper | `printed_annotations::every_kind_of_field_with_no_appearance_prints_its_text_or_is_named` |
| a value typed and not saved (§12.7.8 in the view state) | right | `a_value_typed_and_not_saved_is_the_one_printed` |
| an appearance showing other text, a value drawn invisibly or outside its box | named | `an_appearance_showing_other_text_is_named`, `a_value_shown_invisibly_is_found_missing`, `a_value_placed_outside_the_appearance_box_is_found_missing` |
| signature | right: its appearance is drawn as any widget's; an unsigned one with none owes nothing | no print test of its own |
| pdfium 932's shape | right | `pdfium_932s_shape_a_filled_form_prints_every_value` |

## Redaction

| case | verdict | where; test |
|---|---|---|
| a Redact annotation not applied, with `/AP` | right: drawn (§12.5.5) | `printed_annotations` (stored-`/N` test) |
| without `/AP` | named | `printed_annotations` (no-`/AP` test) |
| `/RO` after the redaction is applied | right: drawn into the page's content by the application (A842), so the page prints it as content | `pdf-transform/tests/pdf_ua_claim.rs` `the_overlay_a_redaction_draws_is_an_artifact` |

## Findings left, in order

1. **The windows' dialog routes do not hold a job on its losses.** ADR 4337 point 5 has a route count
   the named losses before the first sheet is spooled and apply the reader's level (`ask` by default
   in a dialog). `print-windows` does (`print_job::job::decide`); `viewer-gtk`, `viewer-qt` and the
   C ABI print each page and say its sentences on the status line after it is sent. Nothing is lost
   in silence, but nothing is asked either. Building it means interpreting the job's pages before the
   first is spooled, which is the cost point 5 accepted.
2. No print-route test of a person's added annotation, a signature widget's appearance, or the field
   ReadOnly and Locked flags on paper.
