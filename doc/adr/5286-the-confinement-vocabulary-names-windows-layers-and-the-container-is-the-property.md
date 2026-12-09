# 5286 — The confinement vocabulary names Windows' layers, and the container is the property

Session 2635. Status: **accepted and built** (`pdf_sandbox::lockdown::SystemCalls::Windows`,
`WindowsLayers`, `SystemCalls::wire_byte`, `confined-transport`'s greeting). ADRs 4521, 5285;
`doc/todo/35`'s "A `SystemCalls` variant or a wider `Confinement`".

## Context

`Confinement` said "filtered", "Seatbelt" or "unfiltered". A Windows worker under ADR 5285's layers
is none of those: win32k's refusal takes away one half of the system calls and lets the other
through, and the property this crate exists for — no filesystem, no network — rests on the
`AppContainer`'s access checks, as it rests on Seatbelt's `(deny default)` on macOS. Calling it
"filtered" would report a job object as seccomp; calling it "unfiltered" would hide three layers.

A wider `Confinement` was the other road. It has public fields and is built literally in
`viewer-confined`'s tests and `confined-transport`'s, so a field would change every such site; a
variant changes only the two exhaustive matches, both of which spell the greeting byte.

## Decision

1. **`SystemCalls::Windows(WindowsLayers)`**, where `WindowsLayers` is three facts read back from
   inside: `app_container`, `win32k_refused`, `restricted_token`. The job's ceiling is
   `address_space_limit`, named "committed-memory ceiling" by `ceiling_name`, because that is what a
   job object's `ProcessMemoryLimit` bounds.
2. **The container is the property.** `is_enforced` is true for a Windows worker exactly where it is
   in its container; win32k's refusal and the token are depth, as Landlock is under seccomp. So
   `shortfall` says "not confined" without the container and "confined without" with it, naming each
   layer missing, and never names Landlock, which Windows has no counterpart of.
3. **One byte, spelled once.** `SystemCalls::wire_byte` and `from_wire_byte` are the greeting's
   encoding — 0, 1, 2 as before, and `3 | bits` for the three layers — and both greetings, the
   decoder's and `confined-transport`'s, call them rather than each matching the variants.
