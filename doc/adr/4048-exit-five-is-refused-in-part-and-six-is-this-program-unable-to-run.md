# 4048 — Exit 5 is refused in part, and 6 is this program unable to run

Session 2402. Status: **accepted**. Context: review 2397 findings C03, C04, C06, C07, C08 and C14;
`doc/questions/A1412`; RFC 0002 sections 4.4 and 4.5.

**C08.** Exit 4 did not say whether files were written: `render --pages 1-10` with one page over
`--max-pixels` wrote nine and exited 4, as a merge that wrote nothing does. **C14.** A missing or
failing confined worker, a broker that stopped and `Refusal::Threads` exited 2, the document's
status, and a panic exited 101.

**Decision** (the owner's option 1, numbered 5 and 6). `Exit::Partial` is 5: `Report::exit`
answers it where something was refused and `outputs` is not empty. A partial redaction under
`--partial-output` is 5 now, which settles 2324-D02's question for the command line.
`Exit::CouldNotRun` is 6: the three route failures, `Refusal::Threads`, a tool the executor cannot
attempt, the tool-pass bound (C03, which printed the usage and exited 1) and a panic caught in
`main`. The usage text, the module comment and RFC 0002 section 4.4 carry the table.

**The same round's neighbours.** C04: `main` reads `args_os`, and an argument that is not Unicode
is a usage error naming it lossily, where `args` panicked. Carrying such a name through is not
done: the grammar, `Pattern` and the confined protocol are text. C06: the archive conversion's
report goes to stderr whatever `-o` says, and `--list` with `-o -` is a usage error. C07: under
`--report=json` a failure still writes the report's fields, empty, with `error` holding the
status and the sentence (`Report::failure_to_json`). C05: each verb has the list of options its
plan reads, and any other is a usage error naming the option and the verb. The table found
`--info`, `merge`'s documented option, missing from `KNOWN`, so `merge --info` was an unknown
option. It is known now.

**Evidence.** `tests/verbs.rs`: `a_run_refused_in_part_with_files_written_exits_five` (4 before, 5
after), `a_worker_that_cannot_start_is_status_six` (2, then 6), `an_argument_that_is_not_unicode_is_a_usage_error`
(101, then 1), `standard_output_keeps_the_conversion_report_and_refuses_a_listing` (no report before),
`a_failed_run_still_answers_report_json` (empty stdout before), `a_flag_of_another_verb_is_a_usage_error`
(0 before), and the usage assertion in `exit_statuses`. `tests/archive.rs`:
`a_tool_that_cannot_be_attempted_is_status_six_and_no_usage` (1 with the usage before, 6 after).
