# 5350 — The page worker and the archiving runner are started under the interpreter's layers

Session 2643. Status: **accepted and built** (`crates/viewer-confined/src/lib.rs`,
`crates/viewer-host/src/archiving/runner.rs`, `tools/platform-check.sh`). ADRs 5285, 5309, 5310;
`doc/todo/35`.

## Context

ADR 5309 gave `confined-transport` `Host::start_under`, which names the worker's profile so that on
Windows the starter lays that profile's layers on before the worker runs: win32k refused, a
restricted token, the profile's own `AppContainer` where the program's folder grants one, and a
job object at the profile's ceiling. The script's and the media's workers moved; two callers of
`Host::start` stayed, their files another round's: `viewer-confined`'s start of `pdf-view-worker`,
the confined window's page worker, and `viewer-host`'s archiving runner, which starts
`quorra-transform-worker`. Both workers apply `Profile::Interpreter` themselves on Linux and macOS.
And `viewer-host` was the one crate ADR 5310's platform lint left out, because its tests did not
compile for Windows.

## Decision

1. **Both start under `Profile::Interpreter`**, the profile their workers apply on Unix. Off
   Windows `start_under` is `start`, so nothing there changes. `viewer-host` takes `pdf-sandbox`
   as a dependency for the profile's name; it was already in its tree under `confined-transport`,
   and its tests had it as a development dependency.
2. **The page worker's greeting is asserted on Windows**: every layer and the interpreter's 4 GiB
   ceiling as its job's, with no shortfall, beside Linux's assertion of its own layers.
3. **The archiving runner gets no Windows test.** Its worker answers `Unsupported` off Unix
   (`doc/todo/35` item 2), so a conversion from a window on Windows reports a worker that read
   nothing; the start is the right one for the day that worker has its Windows half, and costs
   nothing until then.
4. **`viewer-host`'s tests compile for Windows, and the lint names it.** Three things were Unix's
   without saying so: `tests/audio_in_use.rs`, an instrument built from ALSA's plugins and a named
   pipe, is `cfg(unix)` whole; the archiving runner's tests, whose stand-in workers are shell
   scripts and whose real one has no Windows half, are `cfg(unix)` inside their `cfg(test)`
   module, so Clippy still reads them as tests; and one portal helper and its import, used only by
   `cfg(unix)` tests, follow them.

## Consequences

On the notebook (release): `confinement_windows` asks the interpreter's layers the same pairs as
before — a file, the loopback network, a device context, a privilege and a commit past its
ceiling refused, half its ceiling allowed — 26 of 26 with the decoder's, the script's and the
media's; the page worker's new greeting test passes. The start, the warm median of 39 by
`examples/worker_start.rs`, confined against unconfined (ms), two readings:
`pdf-view-worker` 16.21 and 15.64 against 13.42 and 12.92 — about 2.8 ms of layers, as round 2638
read it (15.84 and 15.85) — and `quorra-transform-worker`, which answers `Unsupported` there and
so measures the layers alone, 10.93 and 10.91 against 8.93 and 8.86.

What `doc/todo/35` still owes is the media worker's ring, the transform worker's Windows half and
`pdf-vfs`'s Windows face; `pdf-vfs` is now the one caller of `Host::start`.
