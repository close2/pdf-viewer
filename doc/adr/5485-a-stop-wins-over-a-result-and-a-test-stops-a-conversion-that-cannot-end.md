# 5485 — A stop wins over a result, and a test stops a conversion that cannot end by itself

Session 2660. Status: **accepted, built**. It moves no ledger row. Code: `Converter::collect` in
`crates/viewer-host/src/archiving/runner.rs`; the test
`shift_escape_stops_the_conversion_and_nothing_is_written` in
`crates/viewer-gtk/src/confined/tests/archiving.rs`. Tests:
`a_result_that_arrives_before_the_stop_is_taken_is_thrown_away` in
`crates/viewer-host/src/archiving/runner/tests.rs`, and the test above. Context: ADRs 4442, 5413.

## What failed

CI run 48310462771 (`xvfb-run -a cargo test -p viewer-gtk`) failed the confined window's Shift+Escape
test with "the confined window never started the conversion" after its two minutes; it passed here.
The log has the answer: the conversion it waited to see running began at 14:14:30.337 and wrote its
200 426 bytes at 14:14:30.508. The test sampled `Converter::process_id()` between turns of the loop,
and that is true only from the worker's spawn until the window's next look takes the conversion's end.
On a runner that converts the application note in 170 ms, one turn that dispatched a few looks — the
other tests of the binary load the same processor — covered the whole conversion, and the state the
test waited for had come and gone. The stop and the "nothing is written" assertion after it were
racing the same 170 ms.

Reproduced here by a plant: a look that sleeps three seconds while a conversion runs fails the old
test exactly as CI did, and passes the new one.

## Decision

**A test of a stop stops a conversion that cannot end by itself.** The test gives the window's
converter the program `viewer_host`'s runner tests already use for the same reason — a
`quorra-transform-worker` that never greets — so the conversion is running whenever the test looks,
and the stop is ordered after the start by construction rather than by how fast the loop turns. The
real conversion through the shipped worker stays the claim of
`shift_a_chooses_and_the_grant_converts_beside_the_document`, which waits for a sentence that stays
said rather than for a state that passes.

**A conversion that finished after its stop was asked for arrives as stopped.** The same race had a
product half: the worker can end and its thread send the result in the moment before Shift+Escape
reaches it, and the stop has already said that nothing is written. `collect` now turns a `Finished`
that arrives while a stop is asked for into `Stopped` with the thread's own sentence, so the file is
never written behind the person's back. Both windows take their conversions through `collect`, so
both are covered.

## The other waits

Every other `turn_until` in the confined window's tests waits on a state its test holds: a worker
busy on a page built not to finish (`amplification`), a clip under `/Mode /Open` that keeps its last
picture until Escape, a poster that stays until the test activates the movie, a settled worker, a
sentence or a written file. None waits on a state that passes by itself.
