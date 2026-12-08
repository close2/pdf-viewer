# 5214 — The confined window publishes §14.7's reading from its worker's answers

Session 2626. Status: **accepted**. ADRs 0214, 0235, 0623, 0630, 1565, 3993, 5069, 5189;
`doc/todo/15` row 1.

## Context

The confined GTK window published nothing to AT-SPI. The in-process windows publish
`viewer_accessibility::Reading::of(&Viewer, …)`, six questions asked of a `Viewer`, and the
confined window has no `Viewer`, only the answers its worker gave (`Heard`, ADR 5069).

## Decision

- **`Reading::of` and `Showing::of` take `&dyn viewer_host::answering::Answering`**, and
  `viewer-accessibility` depends on `viewer-host` for it. The edge points the way ADR 0623 needs it to:
  `viewer-host` (which `viewer-ffi` cross-compiles) never reads `viewer-accessibility`, and every
  host that reads `viewer-accessibility` already reads `viewer-host`. `doc/ui-boundary.md` keeps the
  trait out of `viewer-core`, since what a window asks is `viewer-host`'s.
  `viewer_host::clicked` takes the same trait.
- **The six questions cross only with a batch that wants them** (`Batch::reading`): after the
  bridge is up, which is after the first frame crossed, and then where the reader's page, the
  viewport or the page area's place moved, or a command `viewer_accessibility::republishes` names
  was sent — the in-process window's two conditions. `Heard` holds the answers, with each shown
  page's label and place, and lends them as the viewer's own.
- **`Structured` carries `drawn`**, an untagged page's text (ADR 3993). Without it a confined window
  had nothing to say of an untagged page's text. `every_panel_answer_crosses_a_real_document_unchanged`
  now compares it and the tagging.
- **A client's click waits one exchange for the worker's hit test** (ADR 0235): its point goes out
  as the batch's pointer, and the exchange that answers `FieldAt` there carries out
  `viewer_host::clicked`'s toggle, then the press and the release, as the in-process `act` does.
  A show is a scroll and a caret is a press, a drag and a release, sent at once.

## Consequences

A screen reader is told the same tree of a page in either window. Test, beside the in-process
viewer: the reading from the worker's answers equals the in-process reading, including the
untagged text, before and after a client's click ticks a check box. Planted: `drawn` not encoded,
and the toggle not sent — each failed it.
