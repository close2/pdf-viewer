# 2598 — A filled field's unembedded font takes the claim, and the typing language is a preference

2026-12-07, `pdf-viewer-lane5` on rounds 2587 to 2595 and 2594 (unmerged).

- **The field's `/DA` font (ADR 4989)**: a value typed into a field of a document claiming PDF/UA is
  drawn in the producer's `/DA` font from `/DR` (§12.7.4.3); where that font embeds no program the
  save now removes the claim naming `Unshown::FieldFontNotEmbedded`. Read from the fonts the
  written appearance shows text with, not every font its `/DR`-built resources name. Neither remedy
  reaches the save: the machine face never replaces a font the document defines, and the shipped
  face's embedding (A47) is `pdf-transform`'s; Q2096 asks for the second. Test
  `pdfua::tests::a_typed_field_value_in_an_unembedded_da_font_removes_the_claim_naming_it`, failing
  with the check off and, for its embedded case, with every resource font counted. veraPDF on
  `PDFUA-Ref-2-10_Form` with `example.text.text` filled (`r2598/Form-field.pdf`): no claim; forced
  UA-1, 7.21.4.1-1 and 5-1 only.
- **The B01 witness (ADR 4990)**: `typing_into_a_deep_chains_field_holds_its_name_once` counts the
  bytes held after keystrokes 12 and 24 and allows the second half less than one 4 MiB name, under
  the 64 MiB ceiling; processor time is a 30 s hang guard. Alone: +2 178 bytes, peak 13 269 803,
  0.68 s. Sixteen busy loops on its two processors: the same bytes, 1.26 s, 11.7 s wall. Planted:
  the name as text a keystroke dies at the ceiling; one name held once fails the count (+4 196 545).
- **The typing language in the dialogue (ADR 4991)**: GTK and Qt preferences hold a third entry,
  `Preferences::typing_text`, accepted through `set_with_typing` with the command line's parser; a
  bad tag changes none of the three. Tests: viewer-host
  `the_dialogue_states_the_typing_language_a_save_hears`, viewer-gtk
  `the_preferences_dialogue_sets_the_author_and_the_memo_budget`, viewer-qt
  `the_preferences_entry_asks_for_the_dialogue_and_its_answer_sets_both`.

**Left, in order.** (1) Q2096's answer: the shipped face embedded as the `/DA` font's program,
moving `archive::fonts::described` below `pdf-model`. (2) The C ABI's preferences record and
Windows' keyboard input language. (3) Record 2589's left 3 and 4.

**Gates.** fmt 0 and clippy `-D warnings --all-targets` 0 over pdf-model, pdf-transform,
viewer-core, viewer-host, viewer-gtk, viewer-qt, viewer-ffi, viewer-confined, viewer-ui, pdf-vfs,
print-windows, viewer-accessibility and viewer-device; `platform-check --lint
x86_64-pc-windows-gnu` 0; the three bins 0; nextest `--lib --bins --tests -j 8` under `xvfb-run -a`
of the first nine and print-job 7157 of 7157, the manifest expecting none; rustdoc private of
pdf-model, viewer-core, viewer-host, viewer-gtk and viewer-qt 0; fuzz `cargo check --bins` 0;
conformance 0 after `git add -N`.
