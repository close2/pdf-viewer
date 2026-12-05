# 4537 — The other platforms' `cfg` is linted here, and CI checks what it says

Session 2536. Status: **accepted**. Follows ADR 0194 (the sandbox compiles everywhere) and ADR 1152
(what each target ships); serves `doc/questions/A1905`, which lands the outside macOS pull request
"gated on Linux and CI `macos-latest`".

## Context

CI's `build (macOS)` and `build (Windows)` jobs had failed on every push to `main` for days, and a
red job checks nothing: the macOS pull request could not have its one check. Read from the jobs'
own logs, each failure was one of three kinds:

- **Code only another platform compiles** — a test asking winit for X11 by name, an import used
  only by a Linux test, `ReceivedDescriptor` (uninhabited off Unix) handed to `mem::forget`, a
  function whose only fallible line was `#[cfg(unix)]`, an accessor kept for that X11 test alone.
  No Linux build compiles any of it, so no Linux gate could see it.
- **A premise that went stale** — `deny` on an advisory published after the lock was written
  (RUSTSEC-2026-0620, `curve25519-dalek` 5.0.0, patched in 5.1.0) and a yanked
  `pin-project-lite`; the WinUI job's full-screen sentence after A1157 made the reader's level
  `ask` by default; the device-memory test, whose hook was installed only where a GPU lock file
  is named, so a runner sharing its adapter with nobody never recorded a section's end.
- **A ceiling** — `miri (pdf-render)` reaches its 75 minutes on every run; it is advisory
  (`continue-on-error`) and is left to a round of its own.

## Decision

1. **Each portability defect is fixed by `cfg`, with the reason beside it, never by `allow`.**
   Where a body is fallible on one platform only, `cfg!` keeps the fallible call compiled
   everywhere rather than giving the others an infallible body behind a fallible signature.
2. **`tools/platform-check.sh` takes `x86_64-pc-windows-gnu` and `--lint`.** The gnu target is
   CI's MSVC package list on the toolchain mingw gives this machine (`check` links nothing, and
   the two executables cross-build and link with it too); `--lint` runs Clippy where `check`
   would. `tools/round.sh` prints it in tier 1 for a crate in, or under, that list: 3 s with
   nothing to recheck, 70 s after an edit of `pdf-syntax`, 190 s cold.
3. **macOS stays CI's.** `ring` compiles C against Apple's SDK headers, which are not here, so
   `viewer-ui`, `viewer-ffi` and `viewer-confined` are checked for `aarch64-apple-darwin` only by
   CI; the other six packages of its list check and lint here.
4. **CI's `platforms` step lints** (`tools/platform-check.sh --lint`), and
   `tools/platform-check-audit.py` expects that command: the last lint on the other platforms,
   `viewer-ui/tests/launch_path.rs`'s off-Linux `small_pages` that was always `Ok`, is gone, and the
   one step a THP-less platform has no need of is gated to Linux at its caller.
5. **The section hook is installed with or without a lock** (`gpu_lock_hook::install`): every
   hold is already nothing without a lock file, and the hook is what records a lifetime section's
   end, which the device-memory test asks the same question of on any machine.

## Consequences

What only a runner can confirm: the macOS check of the three packages that reach `ring`, both
platforms' `cargo test -p pdf-sandbox -p pdf-render`, the WinUI window's full-screen sentence under
`--full-screen=enter`, and the rest of CI's `test` job behind the first failing binary (it runs
`cargo test` without `--no-fail-fast`).
