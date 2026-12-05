# 4522 — The macOS confinement as landed: a seventh name that lifts `unsafe`, a ceiling named by what holds it, and a watch that ends before a wait

Session 2533. Status: **accepted**. Context: ADR 4521 (macOS workers enter Seatbelt and their
starting process holds the ceiling), landed from outside pull request #3 with the
contributor kept as author (`doc/questions/A1905`); ADR 2857 (`viewer-display-link`, the fifth
name); ADR 1945 and `doc/questions/A979` (the allowlist of crates that lift `unsafe_code`);
principles 1 and 3.

Reviewing the four commits as this project's own, on a Linux machine that cannot run their macOS
half, decided four things.

1. **`darwin-sandbox` is the seventh crate allowed to lift the denial of `unsafe`.** Its two
   foreign calls, `sandbox_init(3)` and `proc_pid_rusage`, have no binding crate as Linux's
   mechanisms have, and binding them in a crate that reads no PDF byte is what keeps
   `pdf-sandbox` `forbid(unsafe_code)`. The crate's root denies the permission and its `macos`
   module alone lifts it, the shape `viewer-display-link` has. The tree-wide sweep in
   `crates/viewer-qt/tests/unsafe_position.rs` names it, and a seventh name still needs an ADR.
2. **A ceiling is named by what holds it.** `Confinement::ceiling_name` says *address-space
   ceiling* where the worker holds its own `RLIMIT_AS`, and *memory-footprint ceiling* where its
   starting process holds a footprint (Seatbelt). The confined viewer's and the virtual file
   system's refusals of an unaffordable message, and the ring's refusal in
   `confined_transport::Host`, use it. Before, a macOS refusal named a limit macOS never installs.
   That was the pull request's own stated leftover.
3. **The watch ends before an owner waits for a dead worker, and its kill names the ceiling.**
   `Watch::end` stops and joins the watching thread and keeps what it found. Both owners' `died`
   call it before the blocking wait, as their `Drop` already did. The sentence of a death by the
   watch now states the ceiling beside the footprint, which ADR 4521's argument had promised. An
   owner's check that a worker has ended without waiting for it (`try_wait`, `Canceller::ended`)
   still reaps a worker already gone while the watch runs. That leaves the window ADR 4521 already
   names: a reading, then the kill, across an exit, a reap and the system reusing the identifier,
   inside microseconds.
4. **The fourth profile is held the same way.** Main had gained `Profile::Media` after the pull
   request branched. Its 256 MiB ceiling moved beside the others in `lockdown.rs` and into
   `ceiling()`, so `pdf-media-worker` enters the same `(deny default)` profile through `apply_for`.
   `confined_transport::Host` watches it like the other workers. Every confined worker reaches
   Seatbelt through `apply_for`. `quorra-sound` is not confined on any platform (ADR 3317).

## Cost

The macOS code is checked here by reading only: this machine has no Apple target. CI's
`macos-latest` job is its check. It now also runs `darwin-sandbox`'s tests, and the platform check
compiles that crate's test targets.

## Reopening trigger

A binding crate for `sandbox_init` and `proc_pid_rusage` that this project would take as a
dependency, which would remove the seventh name.
