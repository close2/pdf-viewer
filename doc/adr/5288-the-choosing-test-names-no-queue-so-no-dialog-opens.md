# 5288 — The choosing test names the queue no system installs, so no dialog opens

Session 2635. Status: **accepted and built** (`crates/print-windows/tests/confined_worker.rs`'s
`a_confined_json_report_names_the_worker_and_a_job_that_chooses_is_confined_too`). Amends ADR 5253's
second consequence; ADR 5238.

## Context

ADR 5253 left one question to CI: the JSON test's `--choose` half opens the broker's print dialog
where the window station is visible, and on the notebook, reached over SSH, it is not, so the
refusal came back at once. CI run 48196934793 answered it: on `windows-latest` the station is
visible, the dialog opened with nobody to answer it, and the run was ended at the 120 s bound —
the one failing step of that run's `print-windows` job. A test that passes only where no person
could see a dialog depends on the station, not on the code.

## Decision

Both `--choose` runs name `NO_QUEUE`, the queue no system installs, with `--printer`. The choosing
step's first call is the broker's answer for the printers; the job finds the named queue absent and
stops there, before a dialog is asked for, in the worker and in the process alike, and on a system
with no print system the broker's refusal stops it at the same call. The claim is unchanged — a job
that chooses runs its choosing step in the worker and its answer is the process's own — and the test
now also asserts the job did not succeed. The dialog itself is the part only a person can answer,
which `doc/todo/35` already lists.
