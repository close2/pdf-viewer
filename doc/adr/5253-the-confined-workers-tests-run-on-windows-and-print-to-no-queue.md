# 5253 — The confined worker's tests run on Windows, print to no queue, and bound each run

Session 2631. Status: **accepted and built** (`crates/print-windows/tests/confined_worker.rs`, CI's
`print-windows` job's step "The confined worker's tests, run on Windows"). ADRs 5077, 5199, 5238.

## Context

`tests/confined_worker.rs` was written on this VM and never run where its code runs. On the
notebook, round 2631 ran each of its five tests alone under a three-minute limit:

- `a_confined_dry_run_…` failed: it asserted the line a worker with nothing holding it says ("read
  in a worker process"), while on Windows every layer holds and the line is "read in a confined
  worker: …". It also compared the worker with "the process" by running the program twice without
  `--unconfined`, which since ADR 5199 makes both runs confined.
- `a_confined_job_asks_the_broker_for_its_queue_…` hung: both runs sent the fixture to the default
  queue. Over a session with nobody signed in there is no default queue and the one queue there
  is, "Microsoft Print to PDF" on `PORTPROMPT:`, asks a person for a file name. A test machine with
  a person would have printed a sheet.
- `a_worker_that_ends_without_its_report_…` failed: it named `cmd` bare, and the broker creates its
  worker with `CreateProcessW`, which given a bare name looks in no directory but the current one.

A test that cannot run where its code runs tests nothing there, and a hang reports nothing at all.

## Decision

1. **Each test makes its claim the same way on every system.** The dry run's control is
   `--unconfined`; on Windows it asserts every layer held, by name, and off Windows every layer
   open. The queue test's claim is that the broker's answer reaches the report as the process's own
   would: it names a queue no system installs (`NO_QUEUE`), so the answer is the print system's
   refusal, the same in both runs, and nothing is sent anywhere. A stand-in queue was chosen over the
   PDF printer to a named file because the claim is about the answer's path through the broker, not
   about a page; printing through the worker to a file is the job's later step's claim. The
   death test names `cmd.exe` by its path under `SystemRoot`.
2. **No run of the program is unbounded.** `run` reads both pipes on threads of their own and
   waits at most `RUN_BOUND` (120 s) for the program; past it the broker is ended — its worker with
   it, by the job object's kill-on-close — and the test fails saying it waited on a queue, a dialog
   or a worker. A run here reads a one-page fixture and sends nothing, well under a second warm.
3. **CI runs the file on `windows-latest`**, after `quorra-print --install` has granted the build
   directory, as `cargo test --release -p pdf-sandbox -p print-windows --test confined_worker`: the
   first build step builds the test in the same set, so nothing is rebuilt (ADR 5222).

## Consequences

- On the notebook all five hold, alone and together; on this VM all five hold.
- `--choose`'s half of the JSON test opens the broker's dialog where the window station is visible.
  On the notebook it is not, and the refusal returns at once; a runner whose station is visible and
  has nobody to answer would fail at the bound, by name, and that answer is CI's to give.
- A build directory without the install's grant fails the dry run with the broker's refusal, which
  names `quorra-print --install`; the file does not grant anything itself.
