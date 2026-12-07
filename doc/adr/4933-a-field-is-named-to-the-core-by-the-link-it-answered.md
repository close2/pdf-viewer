# 4933 — A field is named to the core by the link it answered, across the wire and the C ABI

Session 2591. Status: **accepted**. Review 2496's B01; the owner's A1744; ADRs 4693, 4741, 4761,
4903, 4925, 4926; ISO 32000-2 §12.7.4.2.

## Context

ADR 4741 left one field's name crossing as text: `Edit::SetField`, `Edit::ChooseFile`,
`Command::{CommitField, CancelField, OpeningList, OpenedList}` and `Event::ListOpens` carried a
`String`, so every window wrote the name out of the `QualifiedName` `Answer::Field` and
`Answer::Fields` had handed it; the confined wire wrote `Answer::Field`'s name, each command's and
the grant's as text; the C ABI's `quorra_field_at`, `quorra_field_name` and the grant's
description made the text whole before copying it. §12.7.4.2's name is the parent's, a PERIOD and
the partial name, so on B01's chain (4096 fields, each `/T` one 64 KiB string) the bottom field's
is 256 MiB, made once a keystroke, kept once a keystroke in the edit log, and again in
`pdf_model::view::ViewState`'s maps of fields typed into.

## Decision

1. **The commands and the grant carry `QualifiedName`**, the link the answers gave; a host hands
   it back. `viewer_host::TypedPaths` and `commit_of`, the windows' `open_list` and the core's edit
   log keep links.
2. **`pdf_model::view::FieldAddress`** is what a call addressing one field takes: text, split at
   each PERIOD as `QualifiedName::parse` splits it, or a name a field tree holds, its link shared.
   `ViewState::{set_field, commit_field, commit_field_by, abandon_typing, choose_file,
   field_value, field_read_only, activate_form_*}` and `is_file_select` take it, so a test or a
   script still names a field as text, and the fields typed into, chosen and held for XFA's
   `change` event are keyed by `QualifiedName`. `restriction::{read_only, decide}` take one;
   `asserted` keeps its text for its callers and writes a name out only where a signature's lock
   lists fields to compare it with.
3. **The text is made where a script or an XFA form reads it**: a commit makes the name the first
   time a keystroke, validate or calculate script or a report needs it, and activates the XFA form
   only where the document states one; the drop-down and selection events make it only for a
   document holding a form, and so do the focus and pointer events `viewer-core` raises
   (`ViewState::holds_form`), which wrote a widget's field name out on every focus change, press
   and hover. `Answer::Field`'s value is read by the link, where it was read by the name's text on
   every click.
4. **The wire writes one name as ADR 4741's table of one name** (the shared partial once, a link a
   level) and its place; `Reply::Field`'s name is a `QualifiedName`.
5. **The C ABI writes a qualified name from its link into the caller's buffer** (`copy_name_out`):
   `needed` is the link's length, so the two-call idiom's first call makes nothing, and the second
   writes the partial names straight into the caller's room. `quorra_field_at`, `quorra_field_name`
   (qualified, or shown where there is no `/TU`), `quorra_events_describe` of a
   `QUORRA_EVENT_LIST_OPENS` and `quorra_owed_text` of a `LIST_OPENS` record do so. A C caller still
   names a field to an edit as text, its own; no entry point is added or removed, so ADR 4903's
   counts and `QUORRA_ABI_VERSION` do not move.

## Consequences

A host typing into a field 64 levels down holds its 4 MiB name once, not once a keystroke; the
wire's message for the bottom field's answer, each command and the grant is about 135 KB rather
than 256 MiB; a C caller asking the bottom name's size is answered from the link. A commit of a
field whose document runs a keystroke, validate, format or calculate script, or holds an XFA form,
still makes the name's text once, because the script asked for it. `Debug` of a command still
writes the name, as `QualifiedName`'s `Debug` does, so the trace a person turns on in `quorra`
writes it as it did.
