# 5160 — CI read: the confined print holds every layer it names, and the default waits on the grant

Session 2619. Status: **accepted**. Successor to ADR 5081's decision 3; ADRs 5157, 5158, 5159.

## Context

ADR 5081 turns `--confined` on by default once CI's "Confine the print worker and print through it"
step passes on `windows-latest` with each layer it reports holding. Three runs were read.

## What they showed

- **48107000695** (`ci/round-2610-1`, cancelled after that step) and **48109912868**
  (`ci/round-2611-1`): memory held (512 MiB refused, 16 MiB given under a 256 MiB job); win32k did
  not — `SetProcessMitigationPolicy` failed with `ERROR_WRITE_PROTECT` (0x80070013) and `CreateDCW`
  was given a device context. The confined dry run was byte-identical and the confined print
  passed check 3 (0.99999987). Tiled-path probe at 72 dpi: `tiling-ring-16` 0.9959,
  `tiling-ring-16.33` 0.8777, `tiling-fill` 0.8646.
- **48135688472** (`ci/round-2619-1`, ADRs 5157 to 5159), its `print-windows` job green: the
  worker's imports name neither `user32.dll` nor `gdi32.dll`; memory held; the device context was
  refused under the policy and given to the control; inside the AppContainer the file and the
  socket were refused and both given to the control; the confined dry run and print passed, check
  3 at 0.99999987 with every layer named in the report. The probe read with ADR 5158's average:
  0.9990, 0.9903, 0.9918.

## Decision

ADR 5081's condition is **met** by run 48135688472. The default is **not** changed in this
session, for one reason the run cannot answer: the AppContainer reads the worker's program only
where `ALL APPLICATION PACKAGES` is granted read and execute on its directory (ADR 5159), CI grants
that itself, and no installer does yet. A default that fails to start the worker on every install
without the grant would trade a stated loss for a print that does not happen. The grant, made by
the install and checked by `quorra-print` before it starts a worker (refusing by name where it is
missing), is the step before the default (`doc/todo/35`).
