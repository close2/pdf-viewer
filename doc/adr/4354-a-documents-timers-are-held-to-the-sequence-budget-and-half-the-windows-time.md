# 4354 — A document's timers are held to the sequence budget and to half of the window's time

Session 2508. Status: **accepted**. Context: review 2483 finding J01; ADR 1702 (a script's timer is
counted in the window's ticks); ADRs 1603 and 3469 (sequence budgets); RFC 0008 section 6.8;
principles 2 and 3. Adobe's *JavaScript for Acrobat API Reference* (`app.setInterval`,
`app.setTimeOut`) states no bound, so each bound below is a choice.

`ViewState::run_timers` ran every due timer with no sequence budget, and timers recur forever.
`MAX_TIMERS` (64) intervals of `MIN_PERIOD` (16 ms), each run to the runner's 100 ms, held one tick
for 6.4 s. Every tick found all of them due again. The window stopped answering, and that included
the menu that would turn scripts off.

**Decision.** In `pdf_model::view::script_timers`:

1. **The timers due at one tick are a sequence**, held to `sequence_budget` with `report_stop`, as
   the open sequence and Table 224's walk are. The timers not reached stay due. The next tick
   begins with the first of them (`Timers::resume_at`) and goes round, so no timer starves.
2. **Timers take at most half of the window's time.** What their runs cost is a debt. The host's
   ticks pay it off at one millisecond for every `SCRIPT_SHARE` (2) milliseconds of tick. While
   1 ms or more is owed, due timers stay due and do not run, and `timer_due` answers at least the
   time left to pay. So a host sleeps instead of ticking at once.
3. **A timer whose run holds the window past `MAX_TIMER_RUN` (50 ms, three frames)
   `OVERLONG_RUNS` (3) times in a row is let go**, and said by the first 60 characters of its
   expression. The runner's result does not say whether a budget stopped a run, so the measure is
   the wall time the view state saw. That measure is what the window lost.

**Evidence.** `tests/sequence_budget.rs`: `the_timers_due_at_one_tick_are_held_to_the_sequence_budget`
took 6 420 ms on main and now stops inside the budget and one run. The test also checks that the
host is asked to sleep while time is owed and that the next tick begins where the last stopped.
`a_timer_whose_runs_are_stopped_by_their_budget_is_let_go_and_said` failed on main (the timer was
still due) and now lets it go and says so.

**Cost.** One `Instant` per timer run and two fields on `Timers`. An animation that costs more
than half the window's time now runs slower than it asked to, which is the trade this decision makes.
