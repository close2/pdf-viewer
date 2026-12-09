# 5446 — The confined window puts a restriction's *ask* in the in-process question

Session 2655. Status: **accepted, built**: `doc/todo/15`'s restriction item. It moves no ledger row.
Code: `crates/viewer-gtk/src/confined/asking.rs`. Tests: `crates/viewer-confined/tests/asking.rs`;
`a_restriction_s_question_is_put_and_its_yes_shows_the_page` and
`a_restriction_s_no_is_said_and_nothing_is_shown` in `crates/viewer-gtk/src/confined/tests/asking.rs`.
Context: `CLAUDE.md`'s four levels, ADR 0814 (the viewer says nothing on a `no`), ADR 2105 (one
question for every subject), ADR 1167 (§12.11.6 at each level).

## The reading

The confined window already sent the reader's levels as `Command::Restrict`, and the worker's viewer
already held what a document restricts at *ask* and raised `Event::Asking`; `Command::Answer` was
already on the wire. So at *ask* an archive, a print, a copy or a document's processing waited in
the worker for an answer this window never offered, and said only that the event was unserved.

## Decision

**The in-process window's question, and its answer.** `Event::Asking` is put by
`crate::host::question_window`, titled by `Asked::Restricted`'s subject and worded by
`viewer_host::asked(operation, notes)` — what `viewer_host::native_window` puts for every in-process
window — and the answer does what `native_window::requests::answer` does for `Asked::Restricted`:
a `no` is said by `viewer_host::declined`, because the viewer says nothing on one, and the answer is
sent as `Command::Answer`. What a `yes` releases comes back as the event this window already serves:
`Event::Opened`, `Event::Printing`, `Event::Archiving`, `Event::Copied`.

The in-process window's `given_up` after §12.11.6's `no` has nothing to do here: a confined tab's
document is its worker's, and the worker's viewer forgets what it held.

## Consequences

The witness is §12.11.6's, two unmet requirements over §12.11.3's threshold, because it is the one
restriction a file states without encryption or a corpus: through the worker the question and the
opening are the in-process viewer's, a `yes` opens and a second finds nothing held, a `no` opens
nothing; in GTK the question is put, its `yes` shows the page and its `no` is said. Each failed under
a plant and passed once reversed (record 2655). `Event::Asking` leaves the unserved list.
