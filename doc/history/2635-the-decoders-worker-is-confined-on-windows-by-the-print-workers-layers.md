# 2635 — The decoder's worker is confined on Windows by the print worker's layers

2026-12-09, `pdf-viewer-lane4`, branch `round-2635` on `round-2631`. `doc/todo/35` option 1.

- **CI run 48196934793** (`ci/round-2631-1`): `deny` failed on the yanked `serde` 1.0.229 (`main`'s
  run 48192421487 too); both lock files hold 1.0.230. `print-windows` failed one step: the JSON
  test's `--choose` half opened the broker's dialog on a runner whose station is visible and waited
  out its bound, the question ADR 5253 left to CI. Both `--choose` runs now name the queue no system
  installs and stop before a dialog (ADR 5288). Its warm starts are a third reading inside CI's band:
  profile 0.491 and 0.488 ms, created 2.338 and 2.348, hello 4.117 and 4.066.
- **Where the layers live** (ADR 5285): `pdf-sandbox` forbids `unsafe` and cannot depend on
  `print-windows`, which reads documents through `pdf-model`. `print-windows`' `abi/confine.rs`
  moved into `windows-sandbox`, a sibling of `darwin-sandbox` and the eighth crate that lifts the
  denial; `print-windows` keeps a face in its own error type.
- **The decoder's worker** is created under the print worker's layers: win32k refused, a restricted
  token, the `AppContainer` `quorra-sandbox-worker` where its program is granted, a job object at its
  profile's ceiling. It reads each layer back and greets with `SystemCalls::Windows(WindowsLayers)`;
  the container is the property (ADR 5286).
- **A defect found by asking**: a confined print of a `DCTDecode` page reported its image undrawn —
  a process in a container may make no pipe, the standard library's and `CreatePipe`'s alike, so the
  print worker could start no decoder, most likely since ADR 5199. It decodes in itself now, as
  Linux's confined workers do, and a test prints such a page in the worker and in the process (ADR
  5289).
- **On the notebook** (release): `tests/confinement_windows.rs` 7 of 7 — a pair per refused thing
  (a file, the loopback network, a device context, a privilege, a commit past the ceiling) and the
  greeting with every layer — and the rest of `pdf-sandbox`'s suite through the confined worker.
  The start (ADR 5287): 12.96 to 14.81 ms warm median confined, 10.71 to 12.19 unconfined.
  `confined_worker` 6 of 6 and `the_job_in_a_worker` 3 of 3; `alphatrans.pdf` prints confined
  with its image, its package the unconfined one's 118 429 bytes.
- `encode.rs` asserts a Windows worker's gigabyte; `quorra`'s first line names layers and grant.

**Gates.** Over `windows-sandbox pdf-sandbox print-windows print-job confined-transport viewer-qt
viewer-ui`: fmt 0, clippy 0, gnu and msvc clippy of the Windows set 0, the gnu lint 0, the platform
audit 0, worker bins 0, nextest 713 of 713, rustdoc 0, fuzz 0, conformance 0.

## Left

The same start for the viewer's other workers on Windows, with their ceilings and probe pairs
(`doc/todo/35`); `confined-transport`'s Windows-target test lint (two unused imports, not this
round's).
