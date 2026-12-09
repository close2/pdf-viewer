# 5447 — A relay whose runner holds nothing polls nothing

Session 2655. Status: **accepted, built**: `doc/todo/15`'s relay item, its first half. It moves no
ledger row. Code: `Relay::ask` in `crates/viewer-confined/src/relay.rs`, `WindowRunners::holds_nothing`
in `crates/viewer-confined/src/window_runners.rs`, the answer's last byte in
`crates/viewer-confined/src/protocol/script_calls.rs`, `viewer_core::ScriptAsks::holds_nothing`,
`pdf_script_worker::ScriptWorker::holds_nothing` and `viewer_host`'s `Desk`. Instrument:
`crates/viewer-confined/examples/relay_cost.rs`, which gains an arm after the document's first run.
Tests: `at_on_a_document_whose_scripts_hold_nothing_is_polled_without_a_call` and
`a_script_waiting_on_a_person_is_polled_until_it_has_finished` in
`crates/viewer-confined/tests/scripts.rs`. Context: ADR 5416, whose second-to-last paragraph named this.

## The measurement

`relay_cost`, release build, 400 rounds each, three runs on this VM under the other lanes' load; the
third arm commits the calculation once before timing. Medians in ms:

| | `off` | `on`, no run yet | `on` after a run, ADR 5416 | `on` after a run, this decision |
|---|---|---|---|---|
| a page turned | 0.10 to 0.13 | 0.09 to 0.11 | 0.50 to 0.52 (6 calls) | 0.08 to 0.09 (0 calls) |
| a key typed into a field | 0.61 to 0.77 | 0.61 to 0.78 | 0.98 to 1.09 (6 calls) | 0.65 to 0.71 (0 calls) |
| a batch of four scrolls | 0.06 to 0.08 | 0.17 to 0.25 | 0.50 to 1.06 (12 calls) | 0.14 to 0.31 (0 calls) |

The ADR 5416 arm is this build with the window never saying that its runner holds nothing, which is
that decision's behaviour exactly. A first set of runs after the change was taken under heavier load
(`off`'s turn itself read 0.08 to 0.31) and is not in the table; its call counts were the same.

## Decision

**Each answer from the window ends with whether its runner holds nothing**, and a relay told so
answers its polls itself until its next run. "Nothing" is the runner's own state, read where it is
kept: `ScriptWorker::holds_nothing` is no script held on a person (so no question and none whose wait
can run out), no trigger queued behind one, no finished run untaken and no withdrawal unsaid. The
desk reports it (`ScriptAsks::holds_nothing`, default `false`, which promises nothing); a runner with
no desk holds nothing while it does not wait; a number with no runner holds nothing.

**This is exact, as ADR 5416's flag is.** A question, a withdrawal and a resumed run all follow from a
script held on a person, and only a run holds one; the relay's next run sets its flag again before the
call, and an answer that cannot be read leaves it as it was. A script that asks is polled for as long
as its question, its answer and its resumed result are outstanding, and not after.

The answer gained a byte, so `MAGIC` moved, `PDFVCF23` to `PDFVCF24`.

## What it leaves, named in `doc/todo/15`

**A batch still goes one command at a time** while a level that runs is held: 0.14 to 0.31 ms for
four scrolls against 0.06 to 0.08 at `off`, about a tenth of a millisecond for a batch. Pipelining needs
the worker to hold a command that arrives while a call waits for its answer — the read is in
`confined_transport::link`, which every confined worker shares — and the reading here does not say
that a tenth of a millisecond is worth that change now.
