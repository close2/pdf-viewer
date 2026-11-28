# 3944 — A mount's canceller is taken once, outside the wire's lock

Session 2328. Status: **accepted**. Context: review 2317's C03; ADR 3943.

## The finding, settled

`pdf_vfs::Confined` holds `Mutex<Host>` for a whole exchange, which has no deadline by decision,
and `canceller()` and `confinement()` took that mutex: the canceller a face is documented to hold
"so that a person who navigated away ... is not waiting" could only be had while no question was in
flight. The unit test `the_canceller_is_reached_while_a_question_is_in_flight` starts a script that
greets as the mount's worker and becomes `sleep`; with the lock taken, the canceller is not handed
over within a second.

## Decision

`Confined` takes the `Canceller` (an `Arc`) and the greeting's `Confinement` once, when the worker
is ready, and answers both without the lock. Cancelling ends the exchange with
`WorkerError::Transport(Cancelled)` through ADR 3943's reap.
