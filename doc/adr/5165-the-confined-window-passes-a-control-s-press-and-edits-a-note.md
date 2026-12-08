# 5165 — The confined window tells the worker a control's press and edits a note's text

Session 2620. Status: **accepted**. ADRs 1726, 1752, 5101, 5141, 5142; `doc/todo/15` row 2.

## Context

ADR 5141 put the in-process window's controls over the confined window's widgets, but GTK's own
gesture inside an entry or a list claims the press before the page area sees it, so the worker's
viewer never heard of a press on a field: Table 194's `/D` and `/U`, and Table 197's `/Fo` and
`/Bl`, ran in process and not through the worker. The in-process window reads that press off the
raw events (`Host::pointer_through_a_control`, ADR 1752). And ADR 5142 showed a note's window
without the editor §12.5.6.14 calls for ("shall be used for editing the parent's text"), because
the in-process editor was written against `Host`.

## Decision

- **A capture-phase controller on the confined window's overlay** reads the primary button's press
  over a placed control and its release wherever it lands, and sends both as `Command::Pointer`
  without moving the keyboard: the in-process window's rule, its `in_a_control` asked of the
  overlay.
- **The note editor is one type** (`host::NoteEditor`): `open` builds the text view, its caret at
  the byte a press was on, and hands every change and Escape to callbacks; `follow` restyles and
  resizes it to the window as now answered. `PlacedPopup` and `note_place` are shared too, so a
  press on a note's text puts the caret where it is in both windows. The confined window puts the
  editor in its overlay, placed by `get-child-position` as its controls are, and sends the text as
  `Edit::SetNoteText`; the worker's answer redraws the editor without rebuilding it.

## Consequences

Row 2 of `doc/todo/15` is done. `host::popup_widget`, which ADR 5142 named, is gone: the confined
window builds `PlacedPopup`s, whose labels `note_place` reads. Tests: a press on the entry over a
field whose `/D` is a go-to turns both viewers to page two; a note retyped through the worker
answers the same window as in process, the editor kept. Planted: the press not sent, and the edit
not sent, each failed its test.
