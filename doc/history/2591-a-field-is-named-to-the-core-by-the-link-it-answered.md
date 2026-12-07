# 2591 — A field is named to the core by the link it answered, across the wire and the C ABI

2026-12-07, worked in the worktree `pdf-viewer-lane6`, on branch `round-2591` on rounds 2584, 2583,
2587 and 2590. Record 2590's left item: review 2496's B01 under the owner's A1744, its last site.

- ADR 4933. `Edit::{SetField, ChooseFile}`, `Command::{CommitField, CancelField, OpeningList,
  OpenedList}` and `Event::ListOpens` carry `QualifiedName`; GTK, Qt, `quorra`, `quorra-confined`
  and the C ABI's window hand back the link `Answer::Field`/`Answer::Fields` gave. `pdf-model`'s
  `FieldAddress` (text or a link) is what `ViewState`'s field calls take; the maps of fields typed
  into, chosen and held for XFA are keyed by the link; a commit, a focus change and a pointer event
  write the name out only for a script, a report or an XFA form (the read of `Answer::Field`'s value
  and the pointer's XFA events wrote it out on every click and hover). The wire writes one name as
  ADR 4741's table of one; the C ABI writes a
  qualified name from its link into the caller's buffer (`quorra_field_at`, `quorra_field_name`,
  `quorra_events_describe` of a list's grant, `quorra_owed_text`), no entry point added.
- Witnesses, B01's chain (4096 fields, each `/T` one shared 64 KiB string), each failing first with
  the base's text crossing planted back:
  viewer-core `hostile_field_commands`, 24 keystrokes, a commit, an Escape and a list into the
  field 64 levels down (4 MiB): refused a 64 KiB allocation at 64 MiB; now 27 MB in 0.65 s.
  viewer-confined `a_deep_fields_name_crosses_the_wire_as_one_link_a_level`: the 64-level answer
  was 4 261 026 bytes; each message is now about 135 KB for the bottom field (256 MiB as text).
  viewer-ffi `a_deep_fields_name_reaches_a_c_caller_only_in_its_own_room`: refused a 64 MiB
  allocation; now 14.9 MB. viewer-host `a_windows_commands_name_a_deep_field_by_its_link`: refused
  64 MiB; now 0.3 MB. viewer-qt `a_deep_chains_bottom_control_sends_its_link`, eight keystrokes,
  a commit, an Escape and the list into the bottom control: ran past its 4 s bound and was killed;
  now 1.7 s, the high-water mark risen under 64 MiB.
- Owner audit file edited to compile only: `viewer-core`'s `signed_field_lock_spec_audit.rs`, one
  `name.to_owned()` now `name.into()` (A868); no assertion touched.
- Ledger: §12.7.4.2 stays `implemented`, its note and tests gain ADR 4933's witness.

**Gates.** Over pdf-model, viewer-core, viewer-host, viewer-gtk, viewer-qt, viewer-ffi,
viewer-confined, viewer-ui, pdf-script, pdf-formcalc and pdf-script-worker: fmt 0, clippy `-D
warnings --all-targets` 0 (with pdf-transform and print-windows), the worker builds 0, the Windows
lint 0, rustdoc private of seven crates 0, fuzz 0; nextest 5518 of 5519, the one failure
`unsafe_position`'s helper count (432 to 433, a fourth `unsafe fn` helper and no entry point),
restated and then passing; conformance 0 once this paragraph was written.

**Left.** The sweep's one site, `pdf-transform/src/archive/signatures.rs`'s `qualified_name` (lane
5's archive this batch), which writes a signature field's name as text for a report; a C caller
naming a field to an edit still passes text, its own.
