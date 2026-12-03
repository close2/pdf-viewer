# 4387 — A test of the exchange gate waits on the gate's own count, never on a sleep

Session 2514. Status: **accepted**. Context: review 2488 finding X01; ADR 4300 (a request between
exchanges waits for the next one); principle 1.

`a_request_between_exchanges_waits_for_the_next_one` ordered its asking thread against the gate
with two 200 ms sleeps. A thread that had not reached the gate after the first sleep passed the
"still waiting" assertion without being tested, and if it reached the gate after the second
exchange had closed, it waited for an exchange that never opened and `join` hung. With a 500 ms
sleep planted before the thread asks, the old test hung until it was killed (exit 124).

**Decision.** `confined_transport::link::waiting_for_an_exchange` answers how many threads wait at
the gate now, read under the gate's lock (zero off Unix, where no exchange closes). The test waits
until that count is one, asserts the thread is not through, runs one exchange, and asserts the
count is zero once it has closed — the fact `while_the_host_waits` promises. A step that is
certain to happen is given sixty seconds before it is called lost, a bound on a hang and never a
margin the property depends on. With the same 500 ms planted, the new test passes.

**Cost.** One public function whose only caller is a test; it reads state the gate already keeps.
