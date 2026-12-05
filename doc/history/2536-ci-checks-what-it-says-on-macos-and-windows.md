# 2536 — CI checks what it says on macOS and Windows

2026-12-05, worktree `pdf-viewer-lane6` on main at `58205d3d1`. ADR 4537.

- **The list, from CI's logs** (main's runs and `ci/round-2533b`'s 47475610195). `build (macOS)`,
  `build (Windows)`: code only they compile — `headless.rs`'s X11 loop test, `physical_cores.rs`'s
  Linux-only import; under them, Clippy on the gnu target found `pdf-syntax`'s
  `io::Error::new(Other, …)`, `pdf-transform`'s `mem::forget` of an uninhabited
  `ReceivedDescriptor` and an always-`Ok` `sync_directory`, `presentation.rs`'s lazy `then`,
  `media_window.rs`'s accessors for the X11 test, and on macOS `pdf-vfs`'s always-`Ok` `unnamed`.
  `deny`: RUSTSEC-2026-0620 (`curve25519-dalek` 5.0.0 → 5.1.0) and yanked `pin-project-lite`
  (0.2.17 → 0.2.19), both lockfiles. `window (WinUI 3)`: the deck's full screen, `ask` by default
  since A1157 — the step now says `--full-screen=enter`. `test`: `device_memory_in_section`, whose
  hook was installed only with a lock file; reproduced here with `PDF_VIEWER_GPU_LOCK=` on lavapipe
  (3 failed), fixed (4 passed). Snapshot jobs: `pdf-sandbox` dead code, already fixed on main.
  `miri (pdf-render)`: its 75-minute ceiling on every run since at least 2026-11-29; left.
- **The gate**: `tools/platform-check.sh --lint x86_64-pc-windows-gnu`, printed in `round.sh`'s
  tier 1; 3 s idle, 70 s after a `pdf-syntax` edit, 190 s cold.
- **Not fixed, not this round's file**: `viewer-ui/tests/launch_path.rs:517`, the off-Linux
  `small_pages` is always `Ok` (`unnecessary_wraps`) — Clippy only, so CI's `check` passes it, the
  local `--lint` gate does not.
- **Only CI confirms**: macOS for `viewer-ui`, `viewer-ffi`, `viewer-confined` (`ring` needs Apple's
  SDK); both platforms' `cargo test -p pdf-sandbox -p pdf-render`; the WinUI sentence; CI's `test`
  job past its first failing binary.
- **Ledger**: no row moves; no clause's code changed.

**Gates.** fmt 0; clippy `--all-targets -D warnings` (ten packages: the touched ones and the
hook's includers) 0; workspace `cargo check --all-targets` 0; Windows gnu: `platform-check.sh` 0,
`--lint` 101 (only `launch_path.rs:517`), the two executables built 0; macOS, six packages: check 0,
clippy 0; `cargo deny check` 0; nextest (`pdf-syntax`, `pdf-transform`, `pdf-vfs`, `viewer-ui`,
`pdf-signature`) 3111 passed, 5 failed — `viewer-ui`'s media tests, 6 of 6 passed once
`pdf-media-worker` was built; `device_memory_in_section` with no lock on lavapipe 4 passed; rustdoc 0
but `pdf-syntax`'s `EMPTY_MAP` link (main's `8467d9138`); fuzz 0; conformance 0.

**Left**: `launch_path.rs:517`, then CI's `platforms` step to `--lint` with the audit's expected
command; `miri (pdf-render)`'s ceiling, read from a run's log.
