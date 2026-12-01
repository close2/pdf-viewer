# 4191 — The windows set the annotation author and the memo budget in one dialogue

Session 2439. Status: **implemented**. Context: `doc/questions/A1346` and `A1283`; ADRs 4171 and
4175, which made both host settings reached only by `--annotation-author`, `--document-memo` and
the C ABI; ADRs 4139 to 4141 (menus and keys on any layout); `CLAUDE.md` section 2's "no
configuration or recent-file scanning" on the launch path.

## The decision

- **One dialogue holds both**, "Preferences…" under the Document menu and Control + Shift + P on
  any layout (`viewer_host::keys::ctrl_meaning`, `WindowAct::Preferences`). The chord follows the
  archive chooser's rule (ADR 1985): Control and Shift on the letter the thing is named after.
  Control + P with no Shift still prints. It goes away while a presentation runs, as every other
  dialogue's key does.
- **One reading for every window**: `viewer_host::Preferences::set` reads the two entries. The
  budget goes through `policy::document_memo`, the command line's own parser. A budget that is not
  a number is refused by name and changes neither preference. An empty or blank name is no name.
  It sends `Command::Author` and `Command::MemoBudget` and says one sentence. The sentence never
  repeats the name, for ADR 4175's trace rule.
- **Remembered as the windows remember their other settings**, in `WindowState`, for the
  window's life, started from the command line's words (`Preferences::stated`). Nothing is
  written to a file or read from one: section 2 forbids configuration scanning at launch, and a
  stored name would be written into a later launch's saves without the reader saying it that
  day. The launch join sends the two commands again where the dialogue moved them while the
  opening thread read, as A738's toggle is sent again (ADR 4141).
- **Each window in its own form.** GTK: a modal `GtkWindow` with two labelled entries, Set, and
  Escape. Qt: a `QDialog` with a `QFormLayout`, through a `QtUpdate::preferences` flag, because Rust
  never calls a Qt object. C ABI: `QUORRA_OWED_PREFERENCES` (the two entries' text, a line feed
  between) answered by `quorra_window_preferences`, and `QUORRA_ACT_PREFERENCES` for the
  viewer-level key table. The Windows host shows the record as a `ContentDialog`, and its
  NavigationView's settings item puts the same dialogue up. `quorra` draws its own chrome and has
  no text entry, so its key says which two command-line words set them.

## Consequences

A reader who started a window from a desktop launcher can name themselves and lower the memo
budget. Neither setting outlives the window. A stored preferences file would be its own decision:
it would need its own place under section 2's rule and its own question about a stored name.
