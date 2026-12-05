# 4520 — The promise job queue as landed: a cut reason, the deadline behind a job, and a clock test with one budget

Session 2532. Status: **accepted**. Context: ADR 4517 (a realm runs its script's jobs) and ADR 4518
(an unhandled rejection is said), landed from outside pull request #4 with the contributor kept as
author; ADR 4392 (a thrown value's text is cut to `MAX_LOG_CHARACTERS`); ADR 1609 (the worker's
deadline); principles 1 and 3.

Reviewing the two commits as this project's own found one defect, confirmed one claim and found
the cause of the flaky test the pull request named.

1. **A rejection's reason was not cut in the XFA realm.** ADR 4392 cuts a thrown value's text
   because it is the script's own words on its way to a report. The document realm's rejection
   note passes through `Record::note`, which cuts it; the XFA realm's becomes the run's refusal
   sentence (`Run::refused`), which nothing cut, so `throw 'x'.repeat(100000)` after an `await` made
   a sentence of 100 049 characters. `jobs::unhandled` now cuts the reason with the same `thrown`
   the endings use. Test first: `xfa_javascript.rs::a_rejections_reason_is_cut_as_a_thrown_values_text_is`
   failed with 100 049 characters and passes.
2. **The step budget's gap inside one job is closed by the worker's deadline**, as ADR 4517's Cost
   says. `end_to_end.rs::a_job_past_its_deadline_is_killed_named_and_the_next_trigger_starts_another`
   moves the existing native-callback runaway after an `await`: the worker is killed at
   `DEADLINE`, the death names the field's format script, and the next trigger gets a new worker.
3. **`a_script_that_spends_no_limit_but_time_is_stopped_by_the_clock` raced two budgets.** Boa 0.22
   counts loop iterations per call frame and never resets the count inside the frame
   (`vm/opcode/iteration/loop_ops.rs`), as `Budget::loop_iterations`'s own documentation says. The
   test's two nested loops therefore share one count of 100 000 under `FIELD_EVENT`, and its premise
   — a script under every loop's limit — was false. Measured on this machine with the wall raised to
   10 s, in the document realm: a 1 000 × 1 000 nesting, each loop far under the limit, ends `LoopIterations(100000)` at
   about 184 ms. Under the 100 ms wall this machine reaches the clock first; a machine twice as fast
   (the contributor's, about 80 ms) reaches the loop limit first. The test now lifts
   `loop_iterations` as it lifts `steps`, so the clock is the only budget left to stop it.

**Cost.** None to the engine beyond one `chars().take()` over a reason's text. The reason is still
formatted whole before it is cut, as a thrown value's text is; its length is bounded by the
`string_units` budget.
