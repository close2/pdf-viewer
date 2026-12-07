# 4998 — A test of the question budget is not raced by the sequence clock

Session 2599. Status: **accepted**. XFA 3.3 page 380; ADRs 2524, 2525, 3469.

## Context

`pdf-script-worker`'s `form_script::a_script_that_puts_too_many_questions_is_ended_with_a_sentence`
failed twice at a load of 60 to 200 and passed six runs after. Its script assigns its field 20 000
times; every assignment is a question across the pipe, and the host answers the 10 001st and every
later one with a refusal (`MAX_QUESTIONS`), so the script ends with that sentence as its error.

The run is ten thousand round trips. The activation it belongs to is held to the view state's
sequence budget of one second (`MAX_SEQUENCE_TIME`, ADR 2525), which `ThroughRunner` checks before
each script it runs. The activation runs a second script after the long one ("after 2 runs", its
report says), and where the long one took longer than the second, the clock refuses the next, the
activation ends on its steps limit, and its report names the clock and the steps limit, not the
questions. Reproduced:
eight copies of the test on one processor (`taskset -c 7`) failed eight of eight at line 349 with
"the activation ended on its steps limit after 2 runs" and "ran longer than their budget of
1000 ms"; a budget of 200 ms fails the same way on an idle machine. The question count itself is
deterministic.

## Decision

The test holds its view's sequences to its out-of-the-way minute (`ViewState::hold_sequences_to`,
ADR 3469's door for a host nobody watches), through a helper `view_off_the_clock`. The bound under
test is a count, and a test of a count must not be raced by a clock; the sequence clock keeps its
own tests (`many_runs_each_under_the_deadline_are_held_to_the_sequence_budget`, and the late merge's),
which stay on the window's second. No code changes: the clock and the count each do what their ADRs
say, and the one wrong thing was a test that read one through the other.

## Consequences

The eight squeezed copies pass, eight of eight. The plant still fails: the host's check raised to
three times `MAX_QUESTIONS` lets the script run past 10 000 and the test fails at its first
assertion with the script's step budget in place of the sentence. The megabyte-assignment test,
squeezed the same way, passed eight of eight unchanged: its text limit stops it in a few questions.

**The same race, three more times.** The two crates' `--features engine` suites, run three times
on one processor (`taskset -c 6`, eight test threads), failed four other tests, each a count whose
run took longer than `Budget::FIELD_EVENT`'s 100 ms of wall: `xfa_javascript`'s
`the_containers_and_the_questions_of_a_run_are_bounded` (a thousand questions), `util_members`'
`a_stream_that_never_ends_meets_the_string_budget_or_the_call_bound` (4 096 calls), `fixtures`'
`a_deep_json_text_is_a_typed_stop` (the child's 2 000-bracket text) and `end_to_end`'s
`what_the_budgets_admit_runs_and_what_they_refuse_is_named_not_fatal` (a 16 MiB buffer). The first
three run in this process and now take `Budget { wall: Duration::from_mins(1), ..FIELD_EVENT }`,
as the containers test's second half already did; the stream test's first case now asserts that
what stopped it was not the clock. Three runs on one processor pass them. The fourth runs in the
worker, whose budget is `FIELD_EVENT` fixed in `worker.rs`; moving its wall for a test would be a
knob on the confined worker's protocol, and is left.

Left for `pdf-model`: an activation stopped by the clock reports the clock and drops the sentence the
script it had already run ended with; whether a stopped activation should say both is a question for
the view state's report, not for this test.
