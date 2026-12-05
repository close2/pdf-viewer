# 4543 — `--wait` follows the job by its status sink and `GetJob`, and status 10 is its ceiling

Session 2537. Status: **accepted**. Builds RFC 0017 §4.2's `--wait`.

## Decision

1. **The job's number** comes from the Print Document Package API: a sink implementing
   `IPrintDocumentPackageStatusEvent` (the `windows` crate's `implement` macro, so `windows-core`
   is a direct dependency) is connected to the target's connection point before the first page,
   and keeps the first non-zero `JobId` and the last `PrintDocumentPackageCompletion`.
2. **The queue** is asked every 500 ms with `GetJobW` level 1. What it means is `wait::ended`,
   pure and tested on Linux: a reported `Failed` or `Canceled`, or `JOB_STATUS_ERROR`, `_DELETED`
   or `_BLOCKED_DEVQ`, is a failure; `JOB_STATUS_PRINTED` is printed; a job gone from the queue
   (`ERROR_INVALID_PARAMETER`) is printed unless it was last seen `_DELETING`; offline, out of
   paper, paused or waiting for a person keeps waiting. Any other `GetJob` failure is read as a job
   still held, so no unanswered call reports a job printed.
3. **The ceiling** is 600 s, or `--wait=SECONDS` (1 to 86 400). Statuses: printed 0 (1 where losses
   were warned); failed **7**, which RFC 0017 §4.2 already gives a job the printer refused; still
   in the queue at the ceiling **10**, added here because neither 0 nor 7 is true of it and a
   script must be able to tell. The report names the job's state in words.
4. `--wait` with `--dry-run` is a usage error: there is no job.

## Consequences

A job that leaves the queue with nothing reporting failure is called printed: that is what the
spooler shows of a printer that does not report back. Only CI's "Microsoft Print to PDF" and the
owner's printers can show what the sink and `GetJob` report on a real queue.
