# 2624 — The print worker is the default, its grant is installed, and its start is measured

2026-12-08, `pdf-viewer-lane4`, branch `round-2624` on `round-2619`. Record 2619's Left;
`doc/todo/35`'s printer items 1 to 3.

- **The grant** (ADR 5197): `quorra-print --install` grants `ALL APPLICATION PACKAGES` read and
  execute on its own folder with the system's `icacls` and reads it back; before every confined
  start the broker reads the worker's (and the decoder's) access-control list for that SID or the
  container's own, and stops with status 3, naming the grant, `--install` and `--unconfined`. The
  Windows snapshot now ships `quorra-print` and its worker, and its README names the step. No
  parent folder needs a grant: a folder under the profile, whose parents grant no package, ran.
- **The start measured** (ADR 5198): the report's `worker` object carries the stages. Ours was
  `CreateAppContainerProfile` asked every job, 15–18 ms; the profile is now found by its derived
  SID and `GetAppContainerFolderPath` (`0x80070002` for a name never made, checked). Warm one-page
  dry run on the notebook: 83 → 55 ms, in-process 33–43 ms. The 6 s of record 2619 was a first
  run: Defender reads a new image once (0.65–0.8 s in the worker's `CreateProcessW`, 1.3 s for
  `quorra-print`), the same with or without a container.
- **The default** (ADR 5199): confined on Windows; `--unconfined` reads in the process and the
  line says it was asked for; `--choose` alone does too, said, until the dialog is brokered.
- **CI**: the `print-windows` job runs `--install` after its build, so every fixture prints through
  the worker; the confinement step refuses an ungranted copy by name, installs it, prints its times.

**Gates.** Over `print-job print-windows pdf-sandbox viewer-ffi`: fmt 0 (after one `cargo fmt`),
clippy `-D warnings --all-targets` 0, the gnu lint 0, gnu and msvc clippy 0, worker bins 0, nextest
527 of 527, rustdoc private 0, fuzz check 0; conformance 0 on its third run (the first two
found this record's Gates line and `quorra-print` unchecked by `tools/platform-check.sh`, which now
lints `print-windows`). On the Windows 11
notebook the release build refused an ungranted copy, installed it, and its confined dry run was
byte-identical to the `--unconfined` one.

## Trap

PowerShell 7 from the Store is a packaged app: a `DeleteAppContainerProfile` it calls deletes a
profile under its own package, not the one `quorra-print` made, and answers success. Probe a
container's profile from an unpackaged process, or by a name made in the same one.

## Left

CI's reading of the default and its start times (`ci/round-2624-1`); the restricted token, which
with an AppContainer is a lowbox token made from it; the dialog brokered; the C ABI's worker.
