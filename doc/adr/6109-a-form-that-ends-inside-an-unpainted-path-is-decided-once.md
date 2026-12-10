# 6109 — A form that ends inside an unpainted path is decided once

Session 2738. Status: **accepted**.
Context: ISO 32000-2 §8.10.1, §8.5.2; ADR 1809 (no count of operators refuses a page), ADR 1810,
ADR 4075 (a form that can leave nothing is decided once), ADR 6056 (the redaction's walk bound);
round 2731's record, item 1 of its left list; `doc/questions/Q2239`.
Code: `crates/pdf-model/src/content/markless.rs` (`scan`).
Test: `crates/pdf-model/tests/hostile_form_chain.rs`.

## What was measured

Round 2731's plant — forty forms, each placing the next twice (`/N Do /N Do`), the last
`0 0 m 200 200 l` — is 2^40 placements over forty streams. `pdf_model::interpret` over it, measured
at 8 to 16 levels (`scratch/agent/r2738/probe1.log`, `probe2.log`):

| last form | 12 levels | 16 levels | list bytes | counted peak |
|---|---|---|---|---|
| `0 0 m 200 200 l` | 22 ms | 353 ms | 3 024 → 4 032 | 113 → 130 KB |
| `0 0 m 200 200 l n` | 0.2 ms | 0.2 ms | 252 | 99 → 112 KB |
| `0 g` | 81 ms | 1.0 s | 3 024 → 4 032 | 113 → 130 KB |
| `/P BMC EMC` | 35 ms | 1.0 s | 3 024 → 4 032 | 114 → 131 KB |
| `0 0 1 1 re f` (paints) | 36 ms | 397 ms | 0.5 → 8.5 MB | 0.8 → 11.5 MB |

**The cost is time, not memory.** Memory grows by about a kilobyte a level — the chain of frames —
and nothing a placement keeps outlives it; the time doubles a level, 2.7 µs a placement, so forty
levels is about 34 days. The 2.9 GB round 2731 counted is not the interpreter's: its counted peak at
forty levels, after this change, is 182 KB. A chain that paints is already bounded by what it keeps
(`MAX_LIST_BYTES`, ADR 1810).

## The decision

The ending was the whole difference between the first two rows. ADR 4075 admits a path object ended
by `n`; one the stream ends inside was treated as unfinished, so the form was read at every
placement. It leaves exactly what `n` leaves: `report_leftover` reports a text object left open and
a pending clip, and says nothing of a path, because §8.10.1 makes a form "a self-contained
description" and the path does not reach the stream that invoked it. So `scan` no longer requires
the path ended. A pending `W` and an open `BT` still make the form read, since each is reported.

The forty-level plant now reads in 10 ms of processor time, one placement per form. The redaction's
walk (ADR 6056) and the viewer's page share this interpreter, so both read it so.

## What this does not bound, and why it is a question

A fan-out of forms that set state the once-reading does not admit — `0 g`, a `gs`, an empty marked
section — still costs time exponential in its depth and keeps nothing. Bounding it is a budget of
*work*, and ADR 1809 §4 is the owner's ruling that "a nesting fan-out of streams that keep nothing
runs for as long as its author chose". This round did not refuse anything against that ruling; it
asks, as `doc/questions/Q2239`, whether a host with no person to stop it may set such a budget.
