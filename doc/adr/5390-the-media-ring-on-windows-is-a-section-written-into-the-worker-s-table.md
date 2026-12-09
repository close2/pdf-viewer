# 5390 — The media ring on Windows is a section written into the worker's table

Session 2648. Status: **accepted and built** (`crates/windows-sandbox/src/windows/section.rs`,
`crates/confined-transport/src/ring.rs`, `crates/confined-transport/src/host.rs`,
`crates/confined-transport/src/supervision.rs`, `crates/pdf-sandbox/src/windows_start.rs`). RFC 0015
section 4.3; ADRs 3513 to 3515, 5285, 5309; `doc/todo/35`.

## Context

A video worker writes each picture into a slot of memory the host also maps (ADR 3513). On Linux
the object is a `memfd`, sealed against shrinking, growing and further seals, and passed once with
`SCM_RIGHTS`. Elsewhere `Host::attach_ring` answered `Unsupported` — and the video client requires a
ring, so on Windows no clip played at all. Windows' channel is a pipe and carries no handle, and the
worker runs in an `AppContainer` under a restricted token, so the questions were which object, how
it reaches the worker, and what stands for the seals.

## Decision

1. **An unnamed section backed by the paging file.** Its size is the one it was created with: no
   call shrinks a section, and growing one needs `SECTION_EXTEND_SIZE`. Unnamed, no other process
   can open it by name.
2. **The host writes the handle into the worker's table.** It holds the worker's process — the
   creator's handle, with `PROCESS_DUP_HANDLE` — and duplicates the section into it with
   `FILE_MAP_READ | FILE_MAP_WRITE` and no other right: the worker can map it and cannot grow it,
   change its security or pass on a right it was not given. The `RING` frame's payload is the shape
   followed by the handle's value, eight bytes big-endian. No access check against the worker's
   token is made, because the worker opens nothing; this is how a container is given memory.
3. **The worker checks the value by mapping it.** A value that names no section of the ring's
   length is refused by the system and nothing is closed; once mapped, the worker closes the handle,
   since the view holds the section. Linux's worker keeps its descriptor to fill the last slot of its
   descriptor ceiling; Windows has no such ceiling, so the one-ring rule is the host's alone.
4. **The calls are `windows-sandbox`'s** (`SharedSection`, `SharedView`), the crate that holds this
   tree's Windows calls, so `confined-transport` keeps `forbid(unsafe_code)`. The soundness argument
   is `inherited_descriptors::shared_mapping`'s: the host maps read-only and copies out through a
   pointer, never a reference, and the worker's `&mut` slots alias nothing another process writes.

## Consequences

On the notebook (release): `pdf-media-worker`'s `tests/video.rs` passes, 22 of 22 with two ignored,
among them the confined worker writing every picture into the ring and the same worker taking a
second clip; `windows-sandbox`'s three section tests pass — what is written through the worker's
view is what the host's copies out, a range past either is refused, a view that asks to execute the
section is refused where one that asks to write is not, and a value naming no section or a shorter
one maps nothing. The ring is attached after the worker's start, which reads 12.71 and 12.94 ms
confined against 10.68 and 10.43 unconfined, the warm median of 38 by `examples/worker_start.rs`.
