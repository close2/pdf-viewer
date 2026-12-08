# 5101 — The confined window sends the pointer, and asks about its point with the batch

Session 2612. Status: **accepted**. ADRs 5069, 5005, 2856, 0166, 0235; `doc/todo/15` row 1.

## Context

ADR 5069 put the window's questions behind one trait, `viewer_host::answering::Answering`, and
the confined GTK window answers it from `Heard`, what its courier asked the worker in the same
exchange as the frame. It named the next step: `LinkAt`, `TextAt` and `FieldAt` depend on where
the pointer is, so no answer to them can be held ahead of time, and the window sent no pointer at
all — a drag could not select, a link could not be followed and a field could not be found.

## Decision

- **The pointer is a command, as it is in process.** The page area's motion controller sends
  `Command::Pointer { action: Moved }` (§12.5.5's rollover appearances need it, not only the
  cursor), and its primary-button drag sends `Pressed`, `Dragged` and `Released`, in device pixels
  of the viewport. The worker's viewer does with them what the in-process viewer does: a drag
  selects, and a release on the link it was pressed on follows §12.6.4's actions there.
- **The point travels with the batch, and the questions about it with the answer.** `Batch`
  carries the pointer's last point; the courier asks `LinkAt`, `TextAt` and `FieldAt` about it
  after the batch's commands — the order in which the in-process window asks them, after the
  pointer's command — and `Heard` answers them for that point only, `Answer::None` for any
  other, as it answers the find bar's places for the needle asked and no other. No second round
  trip and no wait on GTK's thread: the answer is late by at most one exchange (ADR 5069).
- **A held move or drag step is replaced by a newer one of its kind**, the last held command only,
  so a press or a release is never passed over; the viewer reads a drag from its press to its
  latest point, so nothing a person did is lost.
- **The decisions stay `viewer-host`'s.** `Under::at` (the cursor) takes `&dyn Answering` where it
  took `&Viewer`, and `form::field_at`, the first of `clicked`'s two questions, is written against
  the trait and used by `clicked`. The confined window sets the cursor from the answer about the
  point the worker was asked, and a click on a field's widget names the field (§14.9.3's name to
  show) as not yet filled here, rather than doing nothing silently.
- **Tested against the in-process viewer**: three GTK tests give a `viewer_core::Viewer` the
  window's own viewport, levels, open and pointer commands, and compare through the shared
  functions — a link's cursor, a URI handed over, a destination followed; a drag's text and shapes;
  a field's name under a click.

## Consequences

Every pointer move is an exchange when the worker is idle: a frame, a view and seven questions.
The exchange is the cost ADR 5005 already accepted for each command; a move behind a busy worker
coalesces. Filling a field is still on `doc/todo/15`'s list: what kind of field it is needs
`Query::Fields`, which this window does not yet ask.
