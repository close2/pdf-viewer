# 2426 — Every window command has a menu entry, a name and a key on any layout

A fix round on main at `600a7a979`, in the worktree `pdf-viewer-lane3`. It took three findings of
review 2392 (Q10, Q11, Q07). Each was checked at HEAD first. ADRs 4139 to 4142 record the decisions.

- **Q10, keys under any layout (ADR 4139).** This was still open in both windows. GTK's `key_pressed`
  has the same gap as Qt's `keys::stated`: a Cyrillic keyval states nothing. Each window now gives
  the key's place (Qt's `nativeScanCode` or `nativeVirtualKey`, GDK's hardware keycode). For a
  letter of another script, `viewer_host::keys::latin_letter` answers with the United States
  letter at that place. Test `menus_and_keys::a_russian_layouts_o_key_toggles_the_panel` presses
  `Щ` with and without keycode 32: without it, nothing happens, which is the window before; with
  it, the panel moves. The GTK window does the same under Xvfb.
- **Q10, menus (ADR 4140).** This was still open: the Qt bar held only the restriction levels.
  `viewer_host::menu::ENTRIES` names each command by the table's own chord, and choosing an entry
  asks `keys::meaning`. Qt has four headings, filled when opened, with the chord in the shortcut
  column. GTK has a `GtkPopoverMenuBar` in its header, with the chord shown as `accel`. Neither
  installs a shortcut. Planting the removal of one entry failed
  `every_command_the_key_table_states_has_an_entry`.
- **Q11 (ADR 4142).** Qt's half was closed at HEAD (ADR 4046). GTK's four buttons now carry
  "Previous page", "Next page", "Zoom out" and "Zoom in" as their accessible label and tooltip.
- **Q07 (ADR 4141).** This was still open. A View toggle, "Draw text with no font in a
  substitute", sends `Command::NullFontSubstitute`. It is held in `WindowState`, and the launch
  join sends it again. It has no key, because a new `Key` would reach `viewer-ui`. Test: a page
  whose `/F1` refers to a lost object draws 0 pixels before the toggle and draws the text after it.

The drive under Xvfb: with `us` loaded, `o` reached both windows ("key O arrives"). This Xvfb did
not take a `ru` keymap: `setxkbmap` and `xkbcomp` both left `<AD09>` as `o`. So the Russian press
is checked by the tests above, not by a drive. `tools/drive-windows.sh` was not run, because
python3 has no `pikepdf`.

Ledger: no row moved; 12.4.4.2, 12.5.1 and 9.6.2.2 remain `implemented`.

**Gates.** fmt 0 and clippy `-D warnings --all-targets` 0 over `-p viewer-host -p viewer-qt -p
viewer-gtk` with the reverse dependents `viewer-ffi`, `viewer-confined`, `viewer-device` and
`viewer-ui`. `pdf-sandbox --bins` 0. Nextest `--lib --bins --tests` of the same set under
`xvfb-run -a` 0: 1150 passed, none failed, against an empty `expected-failures-current.json`.
Rustdoc `-D warnings --document-private-items` of the three touched crates 0. `fuzz` is not owed,
because it depends on no viewer crate. `cargo test -p conformance` 0 once this paragraph stated the
gates.
