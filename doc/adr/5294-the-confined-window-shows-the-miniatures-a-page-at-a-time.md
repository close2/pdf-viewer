# 5294 — The confined window shows §12.3.4's miniatures a page at a time, asked as GTK binds a row

Session 2636. Status: **accepted, built**. §12.3.4's ledger row stays `implemented`, and its code and
test lists gain the confined window's. Code: `crates/viewer-gtk/src/confined/panels.rs`
(`page_sink`, `hold_the_miniatures`, `show_page_sink`), `crates/viewer-gtk/src/confined/heard.rs`
(`Miniature`), `crates/viewer-gtk/src/confined/courier.rs` (`Batch::miniatures`),
`crates/viewer-host/src/panel.rs` (`page_entry` over `Answering`, `Miniatures::shared`). Context:
ADR 5189 (the panels of one answer), ADR 5069 (the window asks a viewer that may be behind the pipe),
ADR 1303 and ADR 4594 (a row asked again while its item still holds the page), `doc/todo/15` row 1.

## Context

The in-process window's page list asks the host for a row when GTK binds it. The host then reads
`Query::PageLabel` and `Query::Thumbnail` for that page from its own viewer and keeps the decoded
texture in `viewer_host::Miniatures`. It reads one page at a time, never in a loop over the page count
(`CLAUDE.md` principle 2). The confined window cannot answer that question when GTK asks it, because
GTK's thread never waits on the pipe (ADR 5005).

`pages::bind` already handles a host that cannot answer yet. It answers `Busy`, and the row is asked
again from the idle queue and then at waits that double up to a second, for as long as the item still
holds that page.

## Decision

1. The confined window's row sink answers from a `Miniatures` cache that sits beside the window. A
   page with no held row goes into `Side::wanted_pages`, and the sink answers `Busy`. The first time a
   page is wanted, the sink also sends a batch. Every batch carries the wanted pages, and the courier
   asks `PageLabel` and `Thumbnail` for each one after the commands. A batch that carries no wanted
   pages asks nothing about any page.
2. `Heard` answers those two questions for the pages its exchange asked about. The window builds the
   row with `viewer_host::page_entry(&heard, page)`, which now reads `&dyn Answering`. It is the same
   function the in-process window calls on its viewer, so a row's label fallback and picture are the
   same on both sides of the pipe. The row is held when its exchange arrives, and the list's next ask
   draws it.
3. The list is built with the other panels when the panels' answers arrive, and the held rows are
   forgotten then, as the in-process window forgets its rows in `build_panels`. The list is appended
   at once rather than from the idle queue. A row bound under the window's borrow answers `Busy` and
   asks again, so nothing reads the worker under that borrow.
4. Activating a row sends `GoTo(Index)`, as the in-process list does.

`pages::Answer::Busy` now also means "asked, and the answer has not arrived".

## Consequences

The miniature of a row arrives one exchange after GTK binds it, rather than in the same call. The
test compares both pages' rows with the in-process rows, page one's `/Thumb` sample for sample. With a
planted change that stops asking `Thumbnail`, the test fails with `left: None` against page one's four
samples. A page that is never bound is never asked about.
