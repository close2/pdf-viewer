# 5142 — The confined window shows the popups the worker's viewer opened

Session 2617. Status: **accepted**. ADRs 5069, 5101, 5141, 0191, 1726; `doc/todo/15` row 2.

## Context

§12.5.1 makes a click on an annotation exhibit its associated object, "such as by opening a popup
window displaying a text note", and §12.5.6.14's window has no appearance stream, so it is nowhere
in the page's marks: the in-process GTK window places a widget for each window `Query::Popups`
answers (`Host::place_popups`). The confined window sends the click to the worker since ADR 5101,
whose viewer toggles the window (`Open::toggle_popup`, ADR 0191), but never asked which windows
were open, so the click did nothing the reader could see.

## Decision

- **The courier asks `Popups` every exchange** and `Heard` answers it; `viewer_host::popup::open`
  is the one reading of the answer, used by both GTK windows, and `viewer_host::popup::windows`
  places them for both.
- **The window is the in-process window's widget** (`host::popup_widget`, the same
  `popup_window` without its editor), put in a layer that takes no pointer, under the chrome and
  over the controls, as in process; it is rebuilt only where the answer changed.
- **Opening and closing stay the worker's decision**: no popup state is kept on this side, so a
  restarted worker's answer is what is shown.

## Consequences

A note's text is shown and not edited here: the in-process window's editor (ADR 1726) sends
`Edit::SetNoteText` from a press inside the window, and the confined window's popup layer takes no
press. That, with the press a control does not pass on (ADR 5141), is what `doc/todo/15`'s second
row still owes.
