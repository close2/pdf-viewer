# 5189 — The confined window shows the panels of one answer, asked when they are shown

Session 2623. Status: **accepted**. ADRs 0223, 0526, 5069, 5141; `doc/todo/15` row 1.

## Context

`Reply` has an owned counterpart for every answer a panel is made of (ADR 0223), and the confined
GTK window showed none of them. Four of the in-process window's six panels are each one answer —
§12.3.3's outline, §8.11.4.3's layers, §12.4.3's threads, §14.3.3's properties — and two are
built from more: §12.3.4's miniatures from pixels a page at a time, §7.11.4's files from a list
whose bytes cross only when one is extracted (`viewer_confined::Attachment` holds no stream).

## Decision

- **One function for the four panels' rows**: `viewer_host::panel::rows(tab, &dyn Answering)`,
  which the in-process window now calls for the contents, layers and threads panels (its
  properties arm keeps its own call, since the same answer names its tab, ADR 1275) and the
  confined window calls for all four over `Heard`.
- **Asked when shown, not every exchange.** The panel's key (`o`, `WindowAct::Panel`) shows a
  notebook built by the in-process window's own `panel_notebook` and wants the answers with the
  next exchange (`Batch::panels`); a turned layer wants them again. Nothing is asked in front of
  page one, and the notebook is hidden until shown, so the page area keeps its width.
- **A press on a row is the in-process command** — `Command::Activate`, `Command::SetGroup` —
  sent to the worker.

## Consequences

The miniatures and the files panel stay in process, named in `doc/todo/15`. Test: the four
panels' rows equal the in-process viewer's for an outlined document, nothing is asked before the
key, and the outline item's press turns both viewers to page two. Planted: the answers not asked
failed it.
