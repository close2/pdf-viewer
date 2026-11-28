# 3943 — A reap kills before it waits, and waits outside the lock

Session 2328. Status: **accepted**. Context: review 2317's C02; ADR 0241 (a cancel a document
cannot decline).

## The finding, settled

`Canceller::reap`, called when the worker's output reaches its end, held the worker mutex across
`child.wait()` without killing, and `cancel`/`kill` take that mutex. A worker that closes its
output and keeps running therefore held the host in `wait` and every cancel behind it — the
watchdogs' wall-clock bound failed exactly where the document controls the worker. The test,
`stream-witness`'s `a_worker_that_closes_its_output_and_keeps_running_is_still_ended`, starts the
witness under a name ending `-mute` (a link): it greets, points descriptor 1 at standard error with
`dup2` (closing the pipe in safe code; the confinement refuses `dup3`, so this witness greets
unconfined and says so) and reads its input forever. On main the cancel did not return within 1 s.

## Decision

`reap` takes the child out of the mutex, kills it, then waits. A worker that closed its output on
the way out is already in `exit_group`, and the kernel keeps the status it is exiting with, so the
kill changes no answer; a worker that did not is ended. `kill` and `cancel` hold the lock only to
signal.

## Not done here

`pdf-sandbox`'s own `died()` (`lib.rs`) waits on its child the same way, without a lock: a decode
worker that closes its output and keeps running holds that host's thread. Same remedy, its own
crate's gates.
