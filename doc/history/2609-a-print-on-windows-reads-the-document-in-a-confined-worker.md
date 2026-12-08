# 2609 — A print on Windows reads the document in a confined worker, and a C caller names the route

2026-12-08, worktree `pdf-viewer-lane6` on the unmerged stack of rounds 2598 to 2606.
RFC 0017 sections 4.4 and 6 (phase 4); `doc/todo/35`; ADRs 4521, 4585, 4903, 5053.

- **The seam (ADR 5077)**: the job runs whole in the worker; every call it made into Windows is a
  `print_windows::system::PrintSystem` method, `ThisProcess` by default and `confined::Brokered`
  in a worker, which asks the broker. The worker is `quorra-print --confined-worker`, given its
  broker's command line; the broker reads the file and the password and writes the dry run.
- **The job object (ADR 5078)**: `abi::confine::hold` puts the worker in a job of 5 GiB committed
  memory per process, kill-on-close, before a byte is sent; a failed hold ends it unread; a death
  is said with the job's peak.
- **win32k (ADR 5079)**: the worker sets `DisallowWin32kSystemCalls` on itself before its hello and
  reads it back; the hello carries the state.
- **The frames (ADR 5080)**: a JSON header and a byte payload, every length limited first.
- **Opt-in (ADR 5081)**: `--confined` until CI has printed through it; the line names each layer
  found, and always the open file system and network. `--choose --confined` is status 9.
- **The route setter (ADR 5082)**: `quorra_print_job_set_route`, header, `Quorra.Interop`,
  `print_a_job.c`; ADR 4903's counts to 457 and 439.
- **Found**: round 2606's `GDI_IS_A_RASTER` had lost its line continuation (six spaces in the
  sentence); restored.
- **CI**: the step "Confine the print worker and print through it" runs
  `examples/confinement_probe.rs` (512 MiB refused in a 256 MiB job, `CreateDCW` refused under the
  policy and given in the control), checks the confined dry run byte for byte, prints through the
  worker and runs check 3. Not run on this VM (no Windows).
- **Plant**: the broker dropping the worker's package fails the dry-run test.
- **Ledger**: no row; principle 3, not the standard.
- **Left** (`doc/todo/35`): read CI; the default; `AppContainer`; a restricted token; the dialog
  brokered; the C ABI's worker.

**Gates.** fmt 0; clippy `-D warnings --all-targets` over print-job, print-windows, pdf-sandbox,
viewer-ffi 0 at the third run (an eight-argument step, the C test past 100 lines); platform-check
`--lint x86_64-pc-windows-gnu` 0 at the second (`AppContainer` backticks); msvc clippy 0; bins 0;
nextest `--lib --bins --tests -j 8` under `xvfb-run -a`: 506 of 507, the one the header test's own
count of entry points, raised, then 6 of 6; rustdoc 0; `cargo test -p conformance` 0.
