# 2659 — `pdf-vfs`'s Windows face is a projection, and the transform worker delay-loads

2026-12-09, `pdf-viewer-lane4`, `round-2659` on `round-2654` (93568e35e).

- **`pdf-vfs` builds on Windows**, which it never had: only the macOS lint named it. Off Unix a
  confined worker is given the document as bytes (ADR 5389) and an `OnDisk` frame is refused by
  name; three latent lints there are `cfg_attr(not(unix), expect(...))`.
- **The Windows face** (ADR 5477): `windows-projection`, Windows' Projected File System behind a
  safe face, each `Prj*` resolved at run time from System32 (absent: `ProjectionError::Unavailable`
  naming the command that turns it on); `pdf-projfs`, the provider over `Vfs` (names without regard
  to case, a placeholder's true size, every name told kept for `forget_all`, writes refused with a
  sentence) and `quorrafs-projected`, its worker on `ConfinedWorkers` under `Profile::Interpreter`.
  Q2160 asks whether an optional feature may stand under a shipped face.
- **A file a person made may be deleted again** (`a_file_a_person_made_may_be_deleted…`): refused,
  it stayed until the projection stopped. The projected test's teardown failures part 1 saw were
  not this: the old `allow` passes 3 of 3 on the notebook once the worker is rebuilt, and Windows
  asks the provider nothing about `clear`'s own deletes, as ADR 5477 says.
- **The transform worker's delay-load** (ADR 5478): three readings of 40 starts, release, warm
  medians confined 17.19/16.63/17.04 ms before and 14.36/13.91/14.18 after; imports at start 16 to
  13. The cost was there, so the change was made.
- **The notebook**: `Client-ProjFS` was off and this round turned it on (no restart). MSVC clippy
  `-D warnings --all-targets` of the four crates 0, rustdoc of the two new 0, `pdf-projfs` 4
  projected + 8 provider tests pass.
- **Plants.** Linux: exact-case resolve, a placeholder of size 0 and a made file's delete refused
  each fail their test. Notebook: a veto ignored, `Host::start` for `start_under` and kept made files each fail.

**Gates.** Over `pdf-vfs pdf-vfs-ffi pdf-fuse pdf-projfs windows-projection pdf-transform`: fmt 0,
clippy 0, the gnu lint with its rustdoc 0, worker bins 0, nextest 1822 of 1822, rustdoc of each 0,
conformance 0 once `quorrafs-projected` joined `install_binaries`.

## Left

The face's writes (RFC 0003 section 5.2); a listing's size of 0 for a file not yet opened
(ADR 5477); Q2160; CI's Windows job does not run the projected tests (its runner lacks
`Client-ProjFS`); `pdf-media-worker`'s imports, unread.
