# 5015 — An activation a limit ends in discovery keeps what its scripts said

Session 2601. Status: **accepted**. XFA 3.3 pages 379–380. Built in `pdf-model`
(`xfa/calculate/activate.rs`'s `Session::discover`). Context: ADRs 2525 (the sequence clock), 4998.

## Context

ADR 4998 left this: an activation the sequence clock stopped reported the clock and the limit and
dropped the sentence the script it had already run ended with. The cause is the discovery pass. To
learn what each calculation reads before any has run, `discover` runs every calculation once on a
copy of the form and keeps only the names it resolved; the sentence of a calculation that threw is
left to the cascade that runs it again on the form. Where a limit ends the activation during
discovery — the clock refusing the second run — that cascade never runs, and the first run's
sentence was said nowhere.

## Decision

`discover` keeps the sentence of each run that ended in one while the activation was still open
(the run a limit refused ends in the limit's own sentence, which `finish` says), and where a limit
has ended the activation by the end of discovery says each, as the cascade would have
(`<label>: its calculation: <why>`). Where nothing ended it, the cascade says them as before, so
nothing is said twice.

## Fixtures

`pdf-script-worker`'s `form_script::an_activation_the_clock_stops_keeps_the_sentence_a_script_it_ran_ended_with`:
two calculations that throw, each run 150 ms late against a 100 ms sequence budget; the clock
refuses the second and the report carries the first's sentence beside the clock's. It failed first,
the report holding only the limit and the clock.
