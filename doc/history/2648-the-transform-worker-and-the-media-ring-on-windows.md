# 2648 — The transform worker and the media ring run on Windows

2026-12-09, `pdf-viewer-lane4`, `round-2648` on `round-2643` (3f5142ed4); then `doc/todo/35`.

- **CI run 48267884990.** `print-windows` green; the worker's `hello` read 4.02 and 4.17 ms inside
  3.67 to 5.46, so ADR 5349's cause holds on the runner. Two reds: `build (macOS)`'s lint, where
  `viewer-host`'s `tests/audio_in_use.rs` was `cfg(unix)` and calls Linux's `mknodat` and
  `F_SETPIPE_SZ` (now `cfg(target_os = "linux")`); and `build (Windows)`, one interpreter probe
  whose container profile was made by five parallel threads at once (ADR 5391).
- **The profile race** (ADR 5391), with the four profiles deleted before each run: two of three
  failed, by `CreateAppContainerProfile` and by `CreateProcessAsUserW` (a profile half made). One
  lock now covers lookup and make, and a failed make is followed by one more lookup.
- **The transform worker's Windows half** (ADR 5389). Its program was never Unix's; its world's port
  was: `confined-transport`'s worker-side `exchange_with_the_host`/`send_to_the_host` were a stub
  off Unix. The port is now one module, writing through standard output's handle duplicated into a
  `File` on Windows, so the page worker gets its faces and relays progress there too. The route
  and the worker lose their `cfg(unix)`; documents cross as bytes; the pool is the machine's width.
  `pdf-vfs` starts under `Profile::Interpreter`: no production code calls `Host::start`. The
  startup sentence on Windows names the confined window's and the conversion's workers.
- **The media ring on Windows** (ADR 5390): an unnamed paging-file section, mapped read-only by the
  host and duplicated into the worker with `FILE_MAP_READ | FILE_MAP_WRITE` alone; the `RING`
  payload carries the handle's value. The calls are `windows-sandbox`'s `SharedSection` and
  `SharedView`. Video did not play on Windows before: the client requires a ring.
- **On the notebook** (release): `confinement_windows` 26 of 26 three times from deleted profiles;
  `video.rs` 22 of 22 (2 ignored), the ring among them; the section's 3; the runner's 18;
  `pdf-transform`'s `confined.rs` 3 of 3, `viewer-confined`'s 40 of 40. Starts, warm median of
  38, two readings, confined against unconfined (ms): `quorra-transform-worker` 17.51/17.30 vs
  14.69/14.04 (it was a stub in round 2643, 10.9), `pdf-media-worker` 12.71/12.94 vs 10.68/10.43.
  The transform worker imports the 16 libraries `pdf-view-worker` does, so the move is its program,
  not a new import; delay-loading ADR 5349's three is not taken for a conversion's start.

**Gates.** Over `windows-sandbox confined-transport pdf-sandbox pdf-transform pdf-media-worker
viewer-host viewer-ui viewer-confined pdf-vfs`: fmt 0, clippy 0, the gnu lint 0, gnu clippy of the
Windows crates 0, msvc clippy on the notebook 0, worker bins 0, nextest 2942 of 2942, rustdoc 0
each, fuzz check 0, conformance 0.

## Left

`ci/round-2648-1`; `pdf-vfs`'s Windows face (RFC 0003); ADR 5349's delay-load for `pdf-view-worker`
(on the confined window's launch path); CI's Windows job could run `video.rs` and `confined.rs`.
