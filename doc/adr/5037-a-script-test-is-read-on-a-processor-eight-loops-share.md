# 5037 — A script test is read on a processor eight loops share

Session 2604. Status: **accepted**. Context: ADRs 1609 (the worker and its deadline), 4998 and 5014
(counts raced by clocks); record 2601's left item 2.

## Context

ADRs 4998 and 5014 held four counts off the clock after a run of the `engine` suites on one
processor (`taskset -c N`, eight test threads) failed them, and left the rest of the in-process
counts under `Budget::FIELD_EVENT` unrun that way. This round ran them: the `engine` suites of
`pdf-script` and `pdf-script-worker` (275 tests) and `pdf-model`'s script, XFA and form tests
(588, by binary and by name), each three times on one processor with eight test threads, then
eight copies of each suite at once on that processor with one thread each. All passed.

**That instrument was not calibrated, and failed its calibration.** With `fixtures`'
`a_deep_json_text_is_a_typed_stop` put back on `FIELD_EVENT`'s 100 ms (the race ADR 4998 fixed),
eight copies on one processor passed it 8 of 8: the processor was not loaded enough to see the race
on this machine. Eight busy loops pinned beside the tests on the same processor (`hogged.sh`) are:
the plant failed 2 of 2 runs, and the same runs failed an unplanted test once,
`end_to_end::a_run_the_engines_budgets_stop_answers_inside_the_deadline`, at its last line,
`slowest < DEADLINE`, with 516 ms, while no run had been killed.

## Decision

1. **The sweep is the loaded one.** A count test is judged on a processor it shares with eight busy
   loops and eight test threads; the instrument is valid because the plant above fails under it.
   Both suites, two runs of each, passed under it; the one test it failed is item 2's.
2. **The deadline test reads the deadline's verdict, not a time it measured itself.** The deadline
   (ADR 1609) is armed around the exchange of one run; the first of the test's ten runs also spawns
   the worker, which no deadline covers, and on a loaded processor that alone passed 250 ms. A run
   the deadline ends is a death, its report names the deadline, and the next run spawns again — so
   the test asserts no death and one spawn, and prints the slowest time for ADR 1609's record.

## Rejected

- **A larger multiple of `DEADLINE`** (the form the deadline's own tests take, `DEADLINE * 4`):
  still a reading of the machine's load, and the test's subject is whether the deadline fired, which
  the worker's deaths already state exactly.

## Consequences

Planted with the worker's wall at 400 ms, past the 250 ms deadline, the test fails on its deaths.
Under the loaded processor, four runs of the four clock-sensitive binaries (`end_to_end`,
`fixtures`, `util_members`, `xfa_javascript`) passed 67 of 67 each. The deadline's own tests
(`spent < DEADLINE * 4`) are clocks by subject and stay.
