# 4141 — A738's substitute is a menu toggle in both toolkit windows

Session 2426. Status: **accepted**. Context: review 2392 finding Q07; `doc/questions/A738`; ADR 2612
(text under a null font entry is drawn in a substitute only where the reader asks).

`Command::NullFontSubstitute(bool)` existed, and the page's report named the setting. No window sent
the command, so A738's "and the host" half was unbuilt.

**Decision.** `viewer_host::menu::ENTRIES` holds a toggle (`Does::NullFontSubstitute`), "Draw text
with no font in a substitute", under View. `WindowState::null_font_substitute` records what was last
sent. It starts false, as A738's "off by default" requires. `menu::chosen` flips it, returns the
command and the sentence the window says. The launch join sends the setting again to the opening
thread's viewer, which never heard it. Qt and GTK show the entry ticked.

**No key.** The table has free letters, but a new `viewer_host::Key` needs a translation in each of
the three windowed hosts. `viewer-ui` is not this round's crate. A setting a reader turns on once
does not need a key.

**Evidence.** `menus_and_keys::the_null_font_toggle_draws_the_text_in_the_substitute` uses a page
whose `/F1` refers to an object the file never wrote (§7.3.10). The page draws no pixel until the
entry is chosen, and draws the text after. A direct `/F1 null` is §7.3.7's absent entry, so it is
reported as no resource and nothing is substituted.
