# 5413 — The confined GTK window converts for the archive in the transform worker

Session 2651. Status: **accepted, built**. It moves no ledger row: no clause's code changed, the
conversion is `pdf_transform`'s and the grant is `viewer-core`'s, both unchanged. Code:
`crates/viewer-gtk/src/confined/archiving.rs`, `crate::host::archive_choice` in
`crates/viewer-gtk/src/host/archiving.rs`, `Strip::archive` in `crates/viewer-gtk/src/confined/tabs.rs`.
Tests: `crates/viewer-gtk/src/confined/tests/archiving.rs`. Context: ADR 1954 (the grant), ADR 1966 (the
chooser), ADRs 4441 to 4444 (the conversion in `quorra-transform-worker`, its stop, and the grant that
crosses without the file), ADR 5006 (`doc/todo/15`'s list), ADR 5166 (a tab per worker).

## Decision

`doc/todo/15`'s first item. The wire already carried both halves: `Command::Archive` to the worker's
policy and `Event::Archiving` back, without the file (ADR 4444). The confined window now does what the
in-process window does with them, by the same functions:

- **The keys** are the in-process rows: Shift+A is `viewer_host::archiving::pressed` over the window's
  choice, Control+Shift+A puts the chooser starting on it, and Shift+Escape stops a conversion running
  and is otherwise Escape's own.
- **The chooser** is the in-process dialogue, made a free function (`archive_choice`) as ADR 5398 made
  `script_window` one; its choice is the window's for its life, held by the strip beside the typing
  language and seeded from `--archive`.
- **The grant** starts `viewer_host::archiving::Converter` in `quorra-transform-worker`, woken by the
  courier's wake, and `Arrived::Finished` is written by `write_beside`.

**The bytes are this side's copy of the document**: the file at the path this window opened, or the
bytes it holds for a §O.2.1 document that has no file — what the in-process window holds of the same
document and nothing more; the worker's bytes never cross (ADR 4444). **A missing transform worker is
refused**, as `quorra-confined` refuses it: the in-process window asks whether to convert in its own
process, which would parse the document in a process this window keeps from parsing any.

**One conversion per tab, not per window.** A tab is a `ConfinedWindow` with a worker of its own (ADR
5166), so the converter is the tab's and closing the tab ends its conversion; the in-process window
holds one for all its tabs. The difference is the one a person can see — two tabs may convert at once —
and it costs nothing a window promises.

## Consequences

Each test failed under a plant and passed once it was reversed (record 2651): the chooser's choice
converts and is written beside (plant: the grant starts nothing); the `--archive` word converts and
Shift+Escape stops it with nothing written, leaving the document's worker running (plant: the stop
finds nothing to stop, so Escape ends the document's worker and the conversion writes its file).
