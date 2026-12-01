# 4140 — Every command the key table states has a menu entry, built from the table

Session 2426. Status: **accepted**. Context: review 2392 finding Q10; ADR 0526; ADR 1145 (the
restriction menus built when opened).

The key table binds about forty commands. The Qt menu bar held only the restriction levels, and the
GTK header bar held only the restrictions button. Find, the panel, presenting, saving, printing,
archiving and the rest were reachable by a key and by nothing else.

**Decision.** `viewer_host::menu::ENTRIES` lists one entry per command. Each entry is a heading, a
label and a chord, the key table's own row. Choosing an entry asks `keys::meaning` what that chord
means, as a key press does, so the menu and the keys cannot disagree. The Escape row whose meaning
depends on a warning names that condition (`Waiting::Warned`). A presentation's rows are left out,
because Table 29's `FullScreen` shows no menu bar.
`menu::tests::every_command_the_key_table_states_has_an_entry` walks every key under every modifier
and fails for a meaning that no entry offers. `each_label_names_what_its_chord_means` pins each
label to its meaning.

The Qt window puts the four headings (Document, Edit, View, Go) ahead of the restriction headings
and fills them when one opens. It shows the chord in the platform's words
(`QKeySequence::NativeText`) after a tab. The GTK window puts a `GtkPopoverMenuBar` in its header
and shows the chord as the item's `accel` attribute. **Neither window installs the chord as a
shortcut.** The key already reaches the table through the window's key handler, and a shortcut
would take the key before a placed field that has the keyboard could.

**Evidence.** Planting the removal of the Measure entry made two tests fail: "the key table states
Window(Measure) and no menu entry offers it". `window_checks` reads the Qt bar's first four
headings, finds "Pages panel\tO" with no shortcut installed, and triggers that entry.
