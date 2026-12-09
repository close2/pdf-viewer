# 5302 — The confined window hands §12.6.4.6's launched non-PDF to this machine at the reader's level

Session 2637. Status: **accepted, built**. The §12.6.4.6 ledger row stays `departed`, and its code
and test lists gain the confined window's. Code: `crates/viewer-gtk/src/confined/files.rs`
(`launched_elsewhere`, `hand_launched_over`), `crates/viewer-gtk/src/confined.rs`
(`Confining::launched_documents`), `crates/viewer-gtk/src/bin/quorra-gtk.rs`. Context: ADR 2171
(the launched-documents level), ADR 5190 (a named file is opened on this side), ADR 5006,
`doc/todo/15` row 1. Restrictions are the reader's (`CLAUDE.md`, principle 3).

## Context

The confined window already reads the file named by §12.6.4.6's launch action on this side, under
`viewer_host::remote`, and gives the bytes to the worker (ADR 5190). The worker's viewer opens a PDF
and says that a file which is not a PDF opened nothing. What becomes of that file was not decided:
the in-process window hands it to this machine's own handler at the reader's launched-documents level.

## Decision

Once the file is read, `viewer_host::policy::launched` decides, the same function the in-process window
calls, at `--launched-documents=`. A program is never started, and that is said. `Refuse` is said.
`Hand` passes the file to `viewer_host::policy::hand_over` and says so, with the level's warning where
there is one. `Ask` puts the in-process window's question (`Asked::LaunchedDocument`); a "no" is said
as declined. The bytes still go to the worker, so its viewer says what the link did in this reader.
A file handed elsewhere does not replace the document in the tab.

## Consequences

The decision is made in one place and the reader sets the level for both windows. The worker gains
nothing: it never names a path or a handler. Two tests show that a refused document and a program are
said and never handed over. With the call to `launched` planted away, both fail at "never said".
