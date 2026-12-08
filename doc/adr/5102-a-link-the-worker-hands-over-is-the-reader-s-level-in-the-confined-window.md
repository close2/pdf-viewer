# 5102 — A link the worker hands over is the reader's level in the confined window too

Session 2612. Status: **accepted**. ADRs 1155, 3280, 5101, 2105; `CLAUDE.md` principle 3.

## Context

§12.6.4.8's URI action is handed over by `viewer-core` as `Event::OpenUri` rather than opened,
because opening is a decision about this machine. The in-process windows carry it out through
`viewer_host::link`'s four levels, *ask* by default, and the confined GTK window named it as
unserved. With the pointer on that window (ADR 5101), a click reaches the event.

## Decision

- **The same decision, the same words.** `Confining` carries `links`, set from `--links` as the
  in-process window's level is; the window resolves the URI against the document's place
  (`resolve_uri`) and asks `viewer_host::link`. *Refuse* and *warn* and *open* end in the policy's
  sentence; *ask* puts the policy's question. Nothing the document says changes the level, and
  the worker cannot reach another program: it hands a string to a host that decides.
- **One dialogue for the question.** The GTK host's two-button question is now
  `host::question_window`, a free function over a parent window and an answer, and
  `Host::put_a_question` calls it; the confined window calls it with `viewer_host::answered`.
  A dismissed dialogue is a decline in both, as it was.

## Consequences

`Event::OpenUri` leaves the confined window's unserved list. A go-to action stays inside the worker,
which turns its own viewer; a remote go-to and a launch still arrive as `Event::NeedsFile`, which
the window still names as unserved (`doc/todo/15`'s list).
