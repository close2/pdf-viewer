# 3956 — A line break inside a list box label is drawn as a space

Session 2337. Status: **accepted** as a documented choice. Context: review 2332 finding M05; ISO
32000-2 §12.7.5.4, §12.7.4.3.

§12.7.5.4 makes each `/Opt` element "a text string that shall be displayed" as one option of the
list, and states no rendering of a carriage return or line feed inside one. The layout joins the
options with line breaks and reads any break as the end of a row, so a label holding one took two
rows, every later option moved down, and the highlight — placed by option index — marked the
wrong row. A CR, an LF or the pair inside a label is drawn as one space. This is a choice, not a
derivation: it keeps one row per option, which is what the clause's list is, and loses nothing
of the label's characters but the break itself. Test: `variable_text::a_list_box_label_with_a_line_break_keeps_one_row`.
