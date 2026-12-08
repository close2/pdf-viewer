# 2619 — The print worker is created confined, and a printed image is read averaged

2026-12-08, `pdf-viewer-lane4`, branch `round-2619` on `1c0a04c9b`. Run 48107000695's red
confinement step; record 2611's Left; `doc/todo/35` phase 4.

- **Win32k from creation** (ADR 5157): CI showed `SetProcessMitigationPolicy` refused with
  `ERROR_WRITE_PROTECT` in a worker that had loaded `user32.dll`, and `CreateDCW` given. The
  broker now creates the worker suspended through `CreateProcessW` with a `STARTUPINFOEXW`
  attribute list (`..._WIN32K_SYSTEM_CALL_DISABLE_ALWAYS_ON`, a handle list of the three pipes),
  assigns the job object, then resumes it. The worker is its own program, `quorra-print-worker`;
  its release build imports no `user32`/`gdi32`, which CI checks with `dumpbin`.
- **AppContainer** (ADR 5159): the worker starts in `quorra-print-worker` with no capability and
  reads `TokenIsAppContainer` back; `confinement_worker` tries a file and a socket inside it and
  without it, for CI to answer.
- **Check 3 averaged** (ADR 5158): a printed image at ≥ 144 dpi is read at its resolution and both
  pages box-averaged to 75 dpi, ADR 0025's area average. Run 48109912868's brush prints:
  ring-16 0.9959→0.9990, ring-16.33 0.8777→0.9903, tiling-fill 0.8646→0.9918; 50 kept pairs pass.
  Q2109 gains the evidence; the default stays off.
- **CI read** (ADR 5160): runs 48107000695 and 48109912868 held memory and not win32k; run
  48135688472 (`ci/round-2619-1`) held every layer, refused the device, file and socket by name and
  read the brush probe at 0.9990/0.9903/0.9918. ADR 5081's condition is met; the default waits on
  the installer's grant to `ALL APPLICATION PACKAGES`.

**Gates.** Over `print-job print-windows pdf-sandbox viewer-ffi`: fmt 0, clippy `-D warnings
--all-targets` 0, the gnu lint 0, msvc clippy 0, worker bins 0, rustdoc private 0, fuzz check 0;
nextest 522 of 523, the one (`shift_a_converts_in_the_worker…`) passing alone — its worker was
relinked mid-run; conformance 0. On a Windows 11 notebook the release probe held every layer
(device refused at `gdi32.dll`'s load, file and socket refused in the container, controls given)
and the confined dry run was byte-identical to the in-process one.

## Trap

A mingw non-LTO link keeps every import an object file of the `windows` crate names, reachable or
not: only the release fat-LTO worker is free of `user32`/`gdi32`. Read imports from the build that
ships.

## Left

The installer's grant to `ALL APPLICATION PACKAGES`, then `--confined` by default; the confined
start's time measured; Q2109's answer; the restricted token.
