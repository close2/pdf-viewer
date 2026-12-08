# 5166 — The confined window holds each document in a worker of its own, in tabs

Session 2620. Status: **accepted**. ADRs 1264, 1275, 5005, 5023; `doc/todo/15` row 1.

## Context

The confined GTK window held one document and said so for every further file named. The
in-process window holds every document in one `viewer_core::Viewer`, under `DocumentId`s, in a
`GtkNotebook` (ADR 1264). One viewer for all would put every document in one worker, so a hostile
document's breach would end the others' reading and a document's bytes would share a process with
another's.

## Decision

- **One document, one worker, one tab.** `confined::tabs::Strip` owns the toplevel, a
  `GtkNotebook` and the documents; each document is a `ConfinedWindow` with its own courier,
  worker and descriptor, so nothing of one document can reach another's worker. The tabs show only
  with more than one.
- **The strip's keys are the shared table's** (`viewer_host::keys::ctrl_meaning`): Ctrl+O opens a
  chosen file in front, Ctrl+Tab brings the next forward, Ctrl+W closes the front document and
  ends its worker, or the window where it is the last; every other key is the front document's.
  The sentences are `viewer_host::documents::opened_beside` and `closed`. Files named after the
  first open behind it once its first page is shown, as in process.
- **The device's lane belongs to the front tab.** Only the front is drawn; at a switch the lane
  is handed over, and pages the old front had out on it become `Stopped`, drawn again when it
  returns. A second device per tab was refused: a device holds the shared lock for its life
  (ADR 2675).

## Consequences

The cost is a process per open document, the confinement's unit stated again. The test opens a
one-page and a two-page document, sees two worker processes, turns only the front, and closes a
tab whose worker then ends while the other's stays. Planted: keys routed to the first document
instead of the front failed it.
