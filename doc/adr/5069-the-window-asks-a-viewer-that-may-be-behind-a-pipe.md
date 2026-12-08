# 5069 — The window asks a viewer that may be behind a pipe

Session 2608. Status: **accepted**. ADRs 5005, 5006, 5023, 0519, 1144, 0244; `doc/todo/15` row 1.

## Context

ADR 5006 found that what the GTK window does beyond drawing could not move onto the confined
worker one module at a time: `NativeWindow`, shared by the GTK, Qt and C windows, asks
`WindowState::viewer` directly, and `viewer_core::Viewer::query` answers by lending from a viewer in
this process. Commands already cross the pipe by value; questions are what tied every window to an
in-process viewer. The confined window cannot ask the worker on GTK's thread either, because the
pipe is the courier's and GTK's thread never waits on it (ADR 5005).

## Decision

- **The seam is one trait, `viewer_host::answering::Answering`**, with `Viewer::query`'s signature:
  the in-process `Viewer` implements it by calling itself, and the confined window implements it
  over `Heard`, the answers its courier asked for in the same exchange as the frame. An answer
  never asked of the worker is `Answer::None`, which is what the in-process viewer says where it has
  nothing — so a decision written against the trait reads the same either side of the pipe, late
  by at most one exchange and never about another page than the one shown.
- **Decisions move onto it once, in `viewer-host`**: the chrome layer's four questions
  (`answering::marked`: selection, focus, the find bar's places, Annex O's highlight), the copy's
  guard and sentence (`copying::copy_command`, `Copied::said`), and a search's command and step
  sentences (`finding`). `NativeWindow` and the GTK window's chrome call these with their own
  `Viewer`; the confined window calls them with `Heard`. The default windows' behaviour is the
  same code moved, and `state.sh launch` is the check.
- **The confined GTK window serves selection, copy and find** on it: Ctrl+A selects through
  `Command::Select`, the shapes cross back and are drawn by the GTK window's own chrome layer, Ctrl+C
  copies through `Event::Copied` to the clipboard, and Ctrl+F's bar asks the needle's places with
  every exchange, starts the search on Enter and asks each next step once the last is answered.
- **What stays named** (`doc/todo/15`): a selection by drag (the window sends no pointer yet), form
  fields, annotations and popups, the panels, accessibility, printing, links, the prompt, tabs,
  media, scripts, archive and save. Each is a question or an event the trait now carries the way
  for; the pointer is the next, since links, fields and drags all start there.

## Consequences

`WindowState::viewer` is still a `Viewer`: the trait is what a decision takes, not what a window
holds, so the Qt and C windows are unchanged until their own confined windows need it. A question
whose answer depends on a pointer position (`LinkAt`, `TextAt`, `FieldAt`) cannot be asked ahead of
time; it is the first that will need an asked-and-answered round trip rather than a held answer.
