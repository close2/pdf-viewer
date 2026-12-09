# 5303 — The confined window fetches Annex O.4's import named by a URL, at the submissions level

Session 2637. Status: **accepted, built**. Annex O's ledger row stays `implemented`, and its code and
test lists gain the confined window's. Code: `crates/viewer-gtk/src/confined/files.rs`
(`fetch_import`, `start_fetch`, `take_the_fetches`, `reach_answered`), `crates/viewer-gtk/src/confined.rs`
(`Confining::submissions`, `ConfinedWindow::fetches`). Context: ADR 1527 (an import named by a URL is
a request to a server), ADR 5190, ADR 5006, `doc/todo/15` row 1.

## Context

Annex O.4's `fdf` parameter may name an absolute URI. The worker has no network, so its viewer asks for
the data with `Event::NeedsFile`. The in-process window fetches it under the reader's submissions level
with `viewer_host::submit::Submitter`.

## Decision

The confined window takes the same decision, `viewer_host::may_fetch_import`, at `--submissions=`.
`Send` and `Warn` start the fetch, and `Warn` says its warning. `Ask` puts `Asked::Fetch`. `Refuse`,
and a "no", are said, and `Command::Supply` with no bytes tells the worker's viewer that the import
was declined. The fetch runs on a `Submitter` thread, created at the first fetch and woken by
`confined::wake`. At the top of each `look()`, `take_the_fetches` sends the answer as
`Command::Respond`. A URL that resolves to a reserved address gets the in-process question
(`Asked::Reach`). A yes fetches again from the addresses it named (`reach_answered`,
`doc/questions/A1755`), and a no is said.

## Consequences

The worker still reaches no server and names none. The test
`an_import_named_by_a_url_refused_is_said_and_fetches_nothing` checks a refusal. With the decision
planted away, it fails at "never said". No test reaches a real server; that path is
`viewer_host::submit`'s own, and its tests cover it.
