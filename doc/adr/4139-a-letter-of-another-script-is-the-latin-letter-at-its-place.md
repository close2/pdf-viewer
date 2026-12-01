# 4139 — A letter of another script is the Latin letter at its place

Session 2426. Status: **accepted**. Context: review 2392 finding Q10; ADR 0526 (one key table for
every host); ADR 1192 (Control selects a table of its own).

The key table binds Latin letters. On a Russian, Greek, Hebrew or Arabic layout, Qt reports an
unmodified letter as that layout's letter (`Qt::Key_Cyrillic_SHCHA` where a United States board
writes `O`), and so does GDK (`Cyrillic_shcha`). Neither window's translation named such a key, so
every unmodified letter binding was lost on those keyboards, and nothing was said. Qt's own XKB
translation looks the Latin letter up only for a Control chord and for its shortcut map. There it
looks the keycode up in a Latin layout the reader configured, and in the United States layout where
there is none.

**Decision.** Where a toolkit reports a letter outside the Latin script (`keys::beyond_latin`), the
host asks `viewer_host::keys::latin_letter` for the letter a United States layout writes on that key.
Both windows give it the key's place: the XKB keycode under X11 and Wayland
(`QKeyEvent::nativeScanCode`, GDK's hardware keycode), and the virtual-key code under Windows. A
Latin letter, including one with a diacritic, is never moved by its place.

**Cost, stated as a choice.** A reader who has configured a second Latin layout beside the non-Latin
one (German beside Russian) gets the United States letter at that place, so the German `z` key
gives `y`. Qt's Control fallback would use the German letter. The toolkits do not hand a host the
reader's other layouts in one shape. A fixed rule that the windows share is one a person can learn.

**Evidence.** `viewer-qt` `keys::tests::a_cyrillic_letter_is_the_latin_letter_at_its_place` and
`host::tests::menus_and_keys::a_russian_layouts_o_key_toggles_the_panel` press `Щ` with and without
keycode 32. Without it, the panel stays as it was, which is the window before this decision. With
it, the panel moves. `viewer-gtk` `chrome_tests::a_russian_o_key_and_the_menu_reach_what_the_keys_reach`
does the same in a window under Xvfb.
