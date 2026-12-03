# 4390 — The format walk is held to the sequence budget

Session 2514. Status: **accepted**. Context: review 2483 finding J02; ADR 3469 ("every
sequence"); ADR 4354 (timers); RFC 0008 section 6.5; principles 2 and 3.

`ViewState::refresh_formatted` runs the `/F` script of every field whose value differs from the
one it last formatted. It runs when the runner arrives and again after every commit, timer and
value-changing action, and it had no sequence budget. A hundred fields whose formats each cost
50 ms held the window's thread for five seconds. A thousand fields, each spending the runner's
100 ms, would hold it for 100 s.

**Decision.** The walk is a sequence of scripts, held to `sequence_budget` with `report_stop` in
the same way as the calculation order (ADR 1603) and the timers (ADR 4354). Before each script it
runs, it checks the time it has spent. Once that is past the budget, it says where it stopped and
returns. A field it did not reach keeps no `Displayed` entry, so the next walk formats it and no
field is formatted twice. The test (`the_format_walk_is_held_to_the_sequence_budget`) uses 100
fields at 50 ms against a 250 ms budget. It shows that one walk stops inside the budget plus three
runs, that the stop is counted and said, and that later walks format every field exactly once.

**Cost.** For a form past the budget, the fields after the stop show their unformatted values
until the next walk, and the report says so.
