# 5077 — A confined print worker runs the whole job and asks its broker for every Windows call

Session 2609. Status: **accepted and built** (`print_windows::system`, `print_windows::confined`,
`quorra-print --confined`). RFC 0017 sections 4.1, 4.4 and 6 (phase 4); `doc/todo/35`; ADRs 4521,
4585, 5078 to 5081. Principle 3: "Untrusted input never reaches unsafe code".

## Context

Phase 4 moves the reading of the document — `viewer-core` under the print intent, the XPS writer,
the bands — out of the process that holds win32k and the spooler. The job (`print_windows::job`,
ADR 4585) interleaves the two: a silent job's plan reads the queue's `DEVMODE` and bins, the GDI
route asks the driver `CHECKPNGFORMAT`, a v3 budget its driver kind, the question is a
`TaskDialog`, and delivery is the spool. Two seams were open. Split the job into a broker half and
a worker half, which serialises the job's own state (plan, record, ready package) both ways; or run
the job whole in the worker and turn each call into Windows into a message.

## Decision

1. **The job runs whole in the worker; Windows is a trait.** `print_windows::system::PrintSystem`
   has one method for each safe function the job called — `printers`, `default_printer`,
   `queue_defaults`, `input_bins`, `takes_png`, `choose`, `ask`, `spool`, `spool_bands` — and
   `PrintJob::set_system` takes one. `ThisProcess` calls the crate's functions, and is every job's
   default, so the executable without `--confined`, `viewer-ffi` and every test are unchanged.
   `confined::Brokered` writes each call to the broker and reads its answer. The job's steps take
   `&mut dyn PrintSystem` instead of naming `crate::…`; nothing else in them moved.
2. **What crosses is what crossed into `abi` before**, plus the document going in: names,
   settings, a ticket or the dialog's `DEVMODE`, a package or a band stream, a PNG sample. The
   band stream crosses as bytes and is read by the broker's `ThisProcess::spool_bands` with
   `print_job::gdi::read`, which forbids `unsafe`, so the broker's `unsafe` still sees pixels.
3. **The worker is `quorra-print` itself**, started with `--confined-worker` first and alone: the
   broker passes its own command line (less `--confined`) and the worker reads it with the same
   parser, so `--confined` changes where the job runs and nothing about what it does. The broker
   reads the file and the password and writes the dry run's file from the package the worker sent;
   the worker opens no file.
4. **The dialog is not brokered yet.** `--choose` with `--confined` is status 9 naming phase 4, and
   `Brokered::choose` refuses in words; carrying the dialog's request and answer is the next step.
   `PrintJob::trays` reads this process's queues, since only a broker or an unconfined caller asks.
5. **A worker that ends without its report is status 3**, its exit, its last line on standard error
   and, on Windows, the job object's peak and ceiling said (`ConfinedError::Ended`).

## Consequences

- The confined package is the in-process one byte for byte (`tests/confined_worker.rs`, and CI's
  "Confine the print worker" step on Windows), so check 3 needs nothing new.
- A call's answer costs one round trip on a pipe; a job makes a handful.
- `viewer-ffi`'s C caller is not confined by this: the C ABI's job is `ThisProcess`'s. Starting a
  worker from a library linked into another program needs the worker's path from the host, and is
  written in `doc/todo/35`.
