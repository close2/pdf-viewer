# 6845 — A window whose document is closed or replaced stops its preparation

Session 2830. Status: **accepted**. Context: CLAUDE.md principle 2 (no work nobody will use); review
2317 finding C08; ADRs 1543, 1553, 6805. Code: `crates/viewer-host/src/preparing.rs` (`Preparing`),
`WindowState::preparing` and `NativeWindow::through_the_viewer` in
`crates/viewer-host/src/native_window.rs`, `PreparationStop::raised` in `crates/viewer-core/src/open.rs`;
each window's `prepare` and `take_the_preparation` (`viewer-gtk`, `viewer-qt`, `viewer-ffi`'s
`window.rs`, `quorra`'s `window.rs` and `dispatch.rs`). Tests: `preparing::tests` (three), and
`a_reopen_stops_the_preparation_of_the_document_it_replaces` in each of the four windows.

## Context

ADR 6805 gave `Preparation` a flag and had the confined worker raise it; the four windowed hosts
held only the receiving end of the thread's channel and replaced or dropped it without telling the
work, which read on to its end. Each window prepares once, at the launch open's join; the document
that preparation reads stops being the one anybody will be shown when a command closes it or opens
another file under its identity (`Command::Open` on an open id is a replacement, and emits no
`Event::Closed`), and when the window itself goes.

## Decision

- **One handle, shared**: `viewer_host::Preparing` holds the answer's receiver, the preparation's
  document and its `PreparationStop`, and **dropping it raises the flag** — nothing else holds the
  receiver, so a dropped handle is an answer nobody will take. A window that closes, a window whose
  answer was taken, and a window that drops it on a supersession all go through the same `Drop`.
- **The supersession is read from the command, before the core handles it**:
  `Preparing::forget_if_superseded` drops the handle for a `Command::Close` of its document or a
  `Command::Open` under its identity. Commands rather than events, because a replacement raises no
  close and the launch open's `Event::Opened` arrives after the preparation has started. The three
  toolkit windows call it once, in `through_the_viewer`, which every command of theirs passes; the
  handle therefore moved from each window into `WindowState`. `quorra` calls it at the top of `pump`.
- `PreparationStop::raised` is public so that a host's test reads what it stopped.

## Consequences

A document reopened (§7.6.4.1's second attempt, or a reload) or closed while its outline is read
stops the read at the next of its parts (ADR 6805's bound). Nothing prepares the replacement: the
windows prepare at the launch join only, and a later document reads its outline at first use, as
before. All four windows are tested by a reopen: the toolkit windows start a preparation in the test
and reopen, since the GTK window's main loop may already have taken the join's; `quorra`'s test reads
the join's own, which only its loop's wake takes.
