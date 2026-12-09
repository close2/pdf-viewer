# ADR 5454 — The turn section keeps a watched row's in-band figures

Status: accepted, 2026-12-09. Session 2656, a measure round.
Context: ADR 5373 (the filter keeps every `: OUTSIDE` line), ADR 5269, record 2652.

## Context

`tools/state.sh turn` filters the gate's output to its summary and its misses. Record 2652's quiet
walk found `22060`'s `turn` out and could say its `seventh` and `step` were inside only by reading
the unfiltered output; a later quiet walk in which the row held would leave no figure of it in the
log at all, and that in-band reading is exactly what a record watching the row needs to cite.

## Decision

`TURN_WATCH`, space-separated, names the rows being watched, each by the start of its document's
file name (`TURN_WATCH="22060 personwithdog"`). Every figure line of those rows is kept, inside its
band as well as out; each name is escaped before it enters the filter, so a name is text and never
a pattern. Unset, the section prints what it printed. A variable rather than a list in the script:
which rows are watched is a round's question and changes with the records, and a list written here
would be a fact that decays.
