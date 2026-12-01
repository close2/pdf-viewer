# 4175 — The annotation author is a host preference, empty by default

Session 2435. Status: **accepted**. Context: `doc/questions/A1346` (Q1346 option 1, the owner,
2026-11-29); review 2379; ISO 32000-2 Table 172 `/T`. Amends ADR 0196, which wrote no `/T` ever;
follows ADR 1160's shape for the clock.

## The decision

Table 172's `/T` is "\[t]he text label that shall be displayed in the title bar of the annotation's
popup window when open and active. This entry shall identify the user who added the annotation."
A person's name is not something the core can know, so it is a host's statement, as the clock is:

- `pdf_model::view::ViewState::set_annotation_author(Option<String>)`, an empty name being none.
  `ViewState::save` writes `/T` on every `Added` the reader made, and never on one an FDF or XFDF
  file carried (`Added::imported`): that comment's author is the other file's to state.
- `viewer_core::Command::Author(Option<String>)`, held by the viewer for every open document and
  every later one (`Command::Clock`'s rule), and carried across the confinement as kind 60.
- The preference is the reader word `--annotation-author <name>` in `viewer_host::ReaderWords`, so
  `quorra`, `quorra-confined`, the GTK and Qt windows and the C ABI's `quorra_settings_take_next`
  all read it the one way, and `ReaderSupply` sends it before the first document. The C ABI also
  names it as `QUORRA_READER_ANNOTATION_AUTHOR` (8) for `quorra_settings_reader`, and a session
  states it with `quorra_annotation_author`.
- **Unset by default, and never seeded from the account name** (the owner chose option 1, not 2).
- `quorra --trace` says whether a name was stated and never prints it.

It is a reader word in `reader.rs` rather than an entry of `policy::Settings`, which round 2434
was changing for the memo budget; the word belongs with `--reader-name`'s family in any case.

## Cost

A name, once saved, stays in every later revision under §7.5.6, which is why the default is empty
and nothing reads the machine. A host with a preferences dialogue offers the field; the windows
here take it as a command-line word only.
