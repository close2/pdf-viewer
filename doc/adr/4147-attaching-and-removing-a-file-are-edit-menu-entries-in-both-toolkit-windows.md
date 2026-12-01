# 4147 — Attaching and removing a file are Edit menu entries in both toolkit windows

Session 2428. Status: **accepted**. Context: review 2392 finding Q08; ADR 0814 (`Edit::Attach` and
`Edit::Detach`, and the two homes of §7.11.4.1); ADR 4140 (the menu built from the key table); ADR
4141 (an entry no key states).

`Edit::Attach` and `Edit::Detach` were sent only by the C ABI's session. Neither toolkit window
offered a way to put a file into a document or to take one out.

**Decision.** `viewer_host::menu::ENTRIES` holds three entries under Edit with `Does::Files`:
"Attach a file to the document…", "Attach a file to a page…" and "Remove an attached file…".
`menu::chosen` returns the `Files` value in `Chosen::files`, and the window puts up its own
dialogue: a file chooser for the first two (`QFileDialog`, `gtk4::FileDialog`), and a list of
`attaching::detachable`'s names for the third (`QInputDialog::getItem`, a `GtkDropDown`). The removal
entry with no file to offer says `NOTHING_TO_DETACH` instead of opening an empty list.

`viewer_host::attaching` holds what both windows share. `read_to_attach` reads the chosen file once
and names it after its own file name. Like `policy::read_chosen`, it takes the path as given and
refuses anything that is not a regular file or is over `CHOSEN_FILE_LIMIT`, because the core holds
the whole file until the save. `Chosen::into_command` sends no `/Desc` and no media type: this
program knows neither, and a type guessed from a file name would put words in Table 44's `/Subtype`
that the person did not say. A file for a page is carried by `Annotating` to the next press
(ADR 4148), because §12.5.6.15's icon needs a place and a menu has none.

The list offers every name `Query::Attachments` answers. The core says by name which of them
`Edit::Detach` cannot reach, so the list does not hide a file the panel shows.

**No key.** For ADR 4141's reason: a new `viewer_host::Key` needs a translation in `viewer-ui`, which
has no file chooser.

**Evidence.** Qt: `reaches_every_edit::a_file_is_attached_to_the_document_and_removed_from_the_menu`
and `a_file_is_attached_to_the_page_where_the_next_press_is`. GTK:
`chrome_tests::a_file_is_attached_and_removed_from_the_menu` opens the removal dialogue on Xvfb and
presses Remove. At HEAD none of these compiles, because no method of either host produced the edits.
