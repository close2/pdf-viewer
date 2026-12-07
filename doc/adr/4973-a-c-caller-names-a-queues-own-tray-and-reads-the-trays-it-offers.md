# 4973 — A C caller names a queue's own tray as `--tray` does, and reads the trays the queue offers

Session 2596. Status: **accepted**. RFC 0017 sections 4.1 and 4.2; ADRs 4586, 4903, 4949.

## Context

ADR 4903 gave the C ABI `quorra_print_job_set_tray` with the five Print Schema words, and ADR 4949
gave `quorra-print --tray` any other word as a tray of the queue's own, matched against the labels
and option names of the queue's `PrintCapabilities`. A C caller (the .NET host among them) could not
name "Tray 2", and had no way to learn which trays a queue offers short of running a job that fails.

## Decision

1. **`quorra_print_job_set_tray` reads the word as `--tray` does**: `print_windows::job::tray_asked`,
   the executable's own reader (ADR 4903 point 4). The five words are the schema's; any other word
   is a tray of the queue's own, looked up when the job is prepared, in the queue it goes to — a
   name the queue does not offer stops the job with status 2 naming every bin it does, and a queue
   whose capabilities cannot be read with 7, exactly as ADR 4949 states for the executable. Only a
   blank word is `QUORRA_OUT_OF_RANGE`.
2. **`quorra_print_job_trays(job, out, cap, needed, exit_status)` lists the trays** of the queue the
   job's printer names, else the default (the queue `--dry-run` looks a tray up in): one line each,
   label, tab, the option's name as the queue writes it, tab, the feature that offers it; each
   option once, at the first feature that offers it. Either of the first two fields is a name the
   setter takes. Failure is status 7 in `exit_status` with the sentence saying why in `out`, so a
   caller learns the reason through the two-call idiom it already uses for the report. It is a
   question about the queue and changes nothing in the job (`PrintJob::trays`).
3. **The list is the job's, not a free function of a printer name**, because the job already holds
   the queue choice (`set_printer`, else the default) and the lookup rule; a second entry point
   taking a name would be a second statement of which queue a job means.

## Consequences

The entry-point counts (`unsafe_position.rs`, `header_and_library_agree.rs`) rise by one.
`QUORRA_ABI_VERSION` stays 2: the new function passes no struct by value (`layouts.rs`' rule). The C#
interop declares it. `c/print_a_job.c` refuses a blank tray, lists the trays, and runs a job naming
`drawer`: off Windows both answer 7 with their reason; on the Windows CI queue the list is the
"Microsoft Print To PDF" driver's and the job answers 2.
