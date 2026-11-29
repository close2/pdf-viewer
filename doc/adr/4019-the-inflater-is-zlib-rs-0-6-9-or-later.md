# 4019 — The inflater is zlib-rs 0.6.9 or later

Session 2371. Status: **accepted**. Context: review 2364 finding D01; ISO 32000-2 §7.4.4;
`CLAUDE.md` principle 3; `doc/questions/A1129`.

## The decision

The lockfiles (`Cargo.lock`, `fuzz/Cargo.lock`) name zlib-rs 0.6.9, moved from 0.6.6 by
`cargo update -p zlib-rs` and nothing else. flate2 stays at 1.1.9: its `zlib-rs = "0.6"` requirement
already admits the patch release, so its own patch release is not needed for the fix and is left to a
dependency round that reads its notes.

## Why

flate2's `zlib-rs` backend holds a `zlib_rs::Inflate` in `Decompress`, and the filter makes one per
`FlateDecode` stream and drops it. zlib-rs before 0.6.9 kept its state as `&mut State` inside the
stream; dropping the value by value retags and protects that reference for the call, and the drop
glue then frees the allocation it points into. Upstream PR 555 ("fix UB when an `Inflate` or
`Deflate` is dropped", merged 2026-11-17, released in 0.6.9 on 2026-11-24) repairs it. No RustSec
advisory names it, so `cargo deny` reports nothing; the undefined behaviour does not depend on the
input, so every document with one Flate stream reached it, in the unconfined process.

## The test

`crates/pdf-syntax/tests/flate_drop_soundness.rs` builds a `Decompress` in a struct field, inflates
one stored block, and drops it by value; and drops a fresh one. Under
`cargo +nightly miri test -p pdf-syntax --test flate_drop_soundness` on 0.6.6 Miri stops with
"deallocating while item [Unique …] is strongly protected" in `zlib_rs::inflate::end` under
`<Inflate as Drop>::drop`; on 0.6.9 both tests pass. Ordinary `cargo test` runs it too, where it
checks only the inflate.

## What a later round must not undo

A lockfile edit that takes zlib-rs below 0.6.9 reintroduces the defect. A move to a newer zlib-rs or
flate2 runs the Miri test first.
