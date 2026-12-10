# 5629 — The ledger's reading order is a program, keyed by the note line, and it cannot see a reading that changed nothing

Session 2678. Status: **accepted**.
Context: ADR 0455 (rank by blame, quote by rank), ADR 0465 (the settled rows are the standing task's
second population), `doc/todo/01`'s binding rule that a sweep is committed as a program before it is run
again.

## Context

`doc/todo/01` states the standing task as an order — `git blame --line-porcelain` over
`doc/conformance/ledger.toml`, keyed by each `note = ` line, oldest first, clauses 7, 8, 9 and 11 before
the interactive ones. Round 2674 ran it as a throwaway script and handed its ranks to the next round in
a brief. Two rounds quoting a rank from two scripts quote two orders.

## Decision

`cargo run -q -p conformance --bin reading_order [-- <family>...]`. `conformance::reading_order::order`
is a pure function of the parsed ledger and the porcelain text, so the bin is the only part that runs
`git`, and a unit test feeds it a three-row ledger and its blame.

- **Keyed by the note line alone**, as the paragraph says, not by the newest line of the row. A row
  whose `test` or `code` gained an entry has had its evidence touched, not its claim read.
- **Ties keep the clauses' numeric order** (`ClauseNumber`'s own), where round 2674's script sorted
  the strings, so §7.6.4.4.10 now follows §7.6.4.4.5. Ranks inside one commit moved; no rank across
  commits did.
- **With no argument every row is listed, the technical families first**; with arguments, only those
  families.

## Consequences

**A reading that finds a note true and changes nothing leaves no commit**, so the row keeps its rank
and the next run prints it first again. The order says where the oldest unrewritten notes are, never
which rows nobody has read. A round resuming another's reading names the clause it resumes from, and
the bin's last line says so. Recording a reading in the row (a key, or a date) would change the
ledger's format and the parser and writer that keep it, for a fact the round's record already holds;
it is not done, and it is the change to make if resuming by clause turns out to lose rows.
