# 6191 — A measured cost leaves the ledger for the ADR that measured it

Session 2748. Status: **accepted and built** (ADR 5861 point 4,
`ledger_notes::no_ledger_note_states_a_measured_cost`).
Context: `doc/questions/A2215` (option a); ADRs 0281, 1023, 5861; `CLAUDE.md`, *Where knowledge
lives* and *On the tension between 2 and 4*.

## Context

ADR 5861 took corpus counts out of the ledger's notes and stopped at a third kind of derived fact: a
cost measured under callgrind or a clock and written into a note in the present tense. It holds for
the commit it was taken on and no gate reads it again, so it decays as a count does. Q2215 named
eight rows; a census of every note found such figures in twenty-five, about sixty in all.

## Decision

1. **ADR 5861 gains a fourth point** (the owner's words: a figure goes as a count does). The note
   keeps the claim — that a construction is cheap, dear, or measured and kept — and cites the ADR
   and the example that measures it again.
2. **Figures no ADR held are recorded here**, as the notes stated them, so that removing them loses
   nothing:
   - §7.3.3: fusing the number reader's two walks was "5.4% of interpreting `doc/todo/44`'s
     witness"; the measurement is `doc/history/589`'s (ADR 0424's session), on `callgrind_interpret`.
   - §14.7: `Query::AccessibilityTree` plus the whole publication was 0.17 to 0.33 ms on a 65-page
     scanned document, `doc/todo/45`'s reading beside ADR 0228's 0.13 to 0.25 ms for the query.
   - §10.7.4: the note said the aliased converter's grid "costs 39% more instructions" where ADR 5797,
     which it cites as the price, measured +29.7% and +27%; and that the hatch construction costs
     "0.13% on the page of the standard itself" where ADR 0268 measured that page not to move. Both
     note figures had no measurement on record; the ADRs' own are what stands.
3. **A gate holds it**: a note may state no number followed by `instructions`, no share of a
   rasterisation, an interpretation or `Document::open`, no `→` between two instruction totals and
   no time measured in `ms` or `s` of this program's work. The shapes are the ones the census found.

## Consequences

- A reader following a note to a price takes one link, to an ADR that keeps the figure's date and
  its arms; the current figure is what the example prints.
- A budget the code sets (a `max_stream_len`, a window of 64 KiB) is a constant, not a measurement,
  and stays in a note.
