# 2533 — The outside macOS confinement pull request lands with its author kept

2026-12-05, worked in the worktree `pdf-viewer-lane5`, on main at `b7c9be450`. The owner's
`doc/questions/A1905` accepted outside pull request #3 by option (a), as round 2532 landed #4.

- **The four commits, cherry-picked.** `git log --format=%an` names the contributor on each. The
  first conflicted in ten files and the third in two. The second and fourth applied cleanly. Its
  ADR 2864 was taken on main by a signature decision, so it is 4521, renumbered inside the first
  pick, and the first and third messages end "Adapted on landing: …". Main had moved each worker's
  descriptor close into `inherited-descriptors`, so the comment the PR rewrote three times now
  stands once, there. Main had also added the build stamp, the ring and a request count beside the
  greeting byte and the watch; the resolutions keep both.
- **Main's fourth profile.** `Profile::Media` came after the PR branched. Its ceiling moved into
  `lockdown.rs`'s `ceiling()`. Every confined worker, `pdf-media-worker` included, enters Seatbelt
  through `apply_for`, and every host watches it, through `confined_transport::Host` or
  `pdf_sandbox`'s connection.
- **The suite's probes.** Main made the file and network probes on Linux assert the filter's
  `SIGSYS` alone (ADR 3525). They now go through `assert_the_confinement_refuses`: that kill on
  Linux, the profile's `EPERM` on macOS.
- **The follow-up (ADR 4522), uncommitted.** `darwin-sandbox` is the seventh crate the tree-wide
  sweep lets lift `unsafe_code`. `Confinement::ceiling_name` comes with a test written first, so a
  macOS refusal names a footprint and not an address space (the PR's leftover). The watch ends
  before a dead worker's blocking wait, and its kill names the ceiling it promised. CI's macOS job
  now tests `darwin-sandbox` and checks its test targets.
- **Defects found.** `Connection::start` was 101 lines once merged, which clippy refuses. Its
  greeting and watch now share one method. `darwin-sandbox`'s crate docs linked two macOS-only
  items, which rustdoc refused on Linux.
- **Not checked.** The macOS code was read only (no Apple target); CI's `macos-latest` checks it.

**Gates.** fmt 0 over the twelve touched crates. Clippy `-D warnings --all-targets` 0 over the same
set. The workspace `cargo check --all-targets` passed. `cargo check --target x86_64-pc-windows-gnu`
passed for `pdf-sandbox`, `confined-transport`, `darwin-sandbox`, `inherited-descriptors`,
`viewer-confined` and `pdf-transform`, with no new warning; `pdf-vfs` is not one of
`tools/platform-check.sh`'s Windows packages. Nextest under `xvfb-run -a` passed 8367 of 8367 over
the touched crates and every reverse dependent of `pdf-sandbox`, `render-gpu` aside, with the audit
diff at failed 0, expected 0. Rustdoc `-D warnings --document-private-items` passed. The fuzz
workspace's `cargo check --bins` passed and its lockfile gained `darwin-sandbox`. The platform-check
audit passed, and `cargo test -p conformance` passed 510 of 510. The launch walk (`tools/state.sh
--round 2533 launch`) printed 37 figures banded and 0 outside, yet exited 101 with no panic line
kept; the same counted test run directly passed, 1 of 1.
