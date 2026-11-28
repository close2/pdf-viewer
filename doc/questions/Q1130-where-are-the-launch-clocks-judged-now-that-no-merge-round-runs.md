# Q1130: Where are the launch gate's clocks judged now that no merge round runs them?

Asked by round 2309 (review 2309, finding 2309-P01). This blocks nothing. Until it is answered, a round
that touches the launch path runs the clocks itself, as round 2302 did.

## The situation

`CLAUDE.md` principle 2 says: "Perf gates run at every merge: cold open, time-to-first-page,
page-turn latency, memory high-water ... A regression fails the gate."

The launch gate has two halves:

- **The counted half**: instructions, bytes read, memory. No machine can move these figures.
- **The clock half**: cold and warm open, first page warm and cold, cold bring-up, and the script
  stage. These figures are judged only with `PDFVIEWER_LAUNCH_CLOCKS` set.

`tools/state.sh`'s launch section says that the merge's `t2-launch_path` sets that variable. Since
rounds run one at a time with no merge round (2026-11-02 and 2026-11-12), the post-merge train is
what runs after each merge. It runs `state.sh launch` without the variable, so every train log
says the clock figures "are not measured". `turn_path` does run with its clocks in the train.

What this cost: `script_first_run_ms` doubled between 2026-11-18 and 2026-11-20 and was first judged
outside its band on 2026-11-28, by a round that happened to run the clocks.

## The options

1. **The train sets `PDFVIEWER_LAUNCH_CLOCKS` inside the clock hold it already takes.** The gate
   re-takes and then declines a figure taken above the load ceiling, so a busy machine prints
   "not judged" rather than failing. The cost is about the time of one clocked launch run per
   merge, plus the hold. This is the round's recommendation.
2. **Every round that touches a crate on the launch path runs the clocks**, as doc/todo/02's map
   already asks of `--test launch_path`. A regression from a crate off that map, which is how the
   script worker's step arrived, would still go unjudged.
3. **A scheduled clocked run**, for example nightly with the daily walks, on whatever main is then.
   It is cheaper, but a step is found up to a day late and over a range of commits.
