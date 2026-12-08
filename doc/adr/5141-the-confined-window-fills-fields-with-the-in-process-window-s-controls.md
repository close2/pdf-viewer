# 5141 — The confined window fills fields with the in-process window's controls, and the worker's answer

Session 2617. Status: **accepted**. ADRs 5069, 5101, 0235, 0244, 0201, 1604, 2791, 3041;
`doc/todo/15` row 2.

## Context

ADR 5101 sent the pointer to the confined GTK window's worker and named a click on a field rather
than filling it, because what kind of field it is needs `Query::Fields`, which the window did not
ask. The in-process GTK window fills a field with real controls over the page (ADR 0235): a
`GtkEntry`, a check button, a drop-down or a list per widget, built by `controls::build` from
`Query::Fields`' answer, each change sent as a `FieldChange` that `Host::field_sink` turns into
`Edit::SetField`, `Command::CommitField`, `Command::CancelField` or `Command::OpeningList`, and the
field's value written back from the next answer (ADR 0201: the host keeps no text of its own).

## Decision

- **The courier asks `Fields` every exchange**, beside the selection and the pointer's questions,
  and `Heard` answers `Query::Fields` from it whole, as the in-process viewer is asked on every
  refresh. `viewer_host::form::fields(&dyn Answering)` is the one reading of that answer, used by
  both GTK windows.
- **The controls are the in-process window's**: `controls::stale`, `controls::build_all` and
  `controls::place` (with `write_back`) are what `Host::place_fields` was, now shared, so the
  rebuild rule, the placement arithmetic and what a control shows are one code either side of
  the pipe. The confined window's sink sends the same commands as `Host::field_sink`, through
  the same `viewer_host::TypedPaths` (a file-select path is the reader's file, read on this side,
  ADR 3041), and `Event::ListOpens` shows a drop-down's list as `Host::open_list` does (ADR 2791).
  `Command::Keys` is told from the same reading of the display's keyboard (`host::keys_held`).
- **The controls are the overlay's own children, placed by `get-child-position`.** The page
  area holds the pointer's gestures (ADR 5101); a `GtkFixed` over it would be picked for every
  press, since GTK picks a widget by its whole box, so a press beside a control would never
  reach the page. A control placed by the overlay is picked only where it stands.
- **A fill is not saved here**: the first `Event::Dirty` says so once, naming `--confined`'s
  absence as the way to save, as every unserved request is said (trap 5).

## Consequences

Each exchange carries the page's fields once more; the in-process window already reads them per
refresh, and a page's fields are few. A press on a control is the control's alone here, where the
in-process window also tells its viewer the press (`pointer_through_a_control`, for a widget's
`/AA` `D` and `U`): the confined window does not yet, and `doc/todo/15` lists it. Editing a note's
text in its window (`Edit::SetNoteText`) is ADR 5142's remainder.
