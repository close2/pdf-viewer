# 2631 — The worker's tests run on Windows, and the C ABI prints through the worker

2026-12-08, `pdf-viewer-lane4`, branch `round-2631` on `round-2629`. Record 2629's Left.

- **CI run 48180885850** (`ci/round-2629-1`) failed one check: `confinement_probe`'s
  `administrators` pair, whose Windows PowerShell could not load `Set-Acl`'s module. The step is a
  `pwsh` step, and the child inherited PowerShell 7's `PSModulePath` (trap 336). The probe now
  removes it from the child's environment (ADR 5255). Every other check of that step held, and the
  warm starts are inside CI's band: profile 0.531 and 0.511 ms, created 2.486 and 2.426, hello 4.197
  and 4.257 (ADR 5223's row: 0.41–0.61, 2.13–3.09, 3.67–5.46).
- **`confined_worker.rs` on the notebook**, each test alone under a limit: the dry run asserted
  the off-Windows line, the queue test printed to the default queue (`PORTPROMPT:`) and hung, and
  the death test named `cmd` bare, which `CreateProcessW` does not look up. Now each test makes one
  claim everywhere: `--unconfined` is the control, Windows asserts every layer held, the queue is
  one no system installs, `cmd.exe` is named by its path, and every run is bounded at 120 s and
  failed by name past it (ADR 5253). CI's Windows job runs it after the install's grant.
- **The C ABI's worker** (ADR 5254): the worker holds the whole job and its broker drives it a
  step at a time. A `steps` start, then `state`, `choose`, `prepare`, `answer`, `deliver` and
  `run` frames, each carrying the broker's settings, each answered with the state it left:
  stage, status, report, findings, question, stop, spool and package (the package once).
  `PrintJob::open_confined` holds a job so; its readers are unchanged. `quorra_print_job_open` is
  confined on Windows with the worker beside the host's program; `quorra_print_job_open_in` names
  the worker or reads in the caller's process; `quorra_print_job_confinement` says which.
  `the_job_in_a_worker.rs` holds every reader to the in-process job's answer, package byte for byte.
  CI's C program is built into the granted build directory and expects its default job confined.

**Gates.** Over `print-windows viewer-ffi`: fmt 0, clippy `-D warnings --all-targets` 0, gnu
and msvc clippy of `print-windows print-job pdf-sandbox` 0, the gnu lint 0, worker bins 0, nextest
243 of 243, rustdoc 0, conformance 0. On the notebook, CI's build line then its test command:
`confined_worker` 5 of 5 and `the_job_in_a_worker` 3 of 3, nothing rebuilt; the probe from `pwsh`.

## Trap

336: Windows PowerShell started from PowerShell 7 cannot load its own modules.

## Left

A person at the notebook to answer the brokered dialog and a confined C job's question; the
`viewer-confined` site of trap 335 (record 2629).
