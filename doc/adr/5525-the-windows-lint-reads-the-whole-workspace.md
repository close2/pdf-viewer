# 5525 — The Windows lint reads the whole workspace

Session 2665. Status: **accepted and built** (`tools/platform-check.sh`). ADRs 4537, 5310, 5438.

## Context

ADR 5310 widened `tools/platform-check.sh --lint`'s list to every crate the shipped ones depend on
whose source names a platform `cfg`, because a dependency is compiled as a library only and its
tests for no other target. That list is kept in step by hand, and it misses what it does not name:
a crate whose tests are platform-sensitive without a `cfg` in its source, a crate gaining its first
`cfg`, a crate added to the workspace. The brief's case, `pdf-model`'s `gwg_output_suite` constant
read only on Unix, was the one ADR 5310's widening found, and the lint has read `pdf-model`'s tests
since.

**The census.** `cargo clippy --workspace --all-targets --keep-going --target
x86_64-pc-windows-gnu` under `-D warnings`, on `round-2659`'s tree: every member compiles and is
clean, test targets, examples and benches included, but four. `conformance`'s `batch`,
`fuzz_seeds` and `fuzz_wrapper` suites call `std::os::unix` (as does its shared `runnable.rs`);
`pdf-fuse` is over `fuser`, whose build script asks for FUSE; `viewer-gtk` and `viewer-qt` stop
at their toolkits' build scripts. Nothing else was found, so nothing was fixed.

## Decision

On both Windows targets the lint reads every workspace member — the root manifest's three globs,
each member's `[package]` name read from its manifest, so the audit's stand-in `cargo` is never
asked — but those four, each named once in the script with why. macOS keeps ADR 5310's list: no
macOS runner or SDK is on this machine to read what the whole workspace costs there, and its
selection is not this round's to change unmeasured.

## Consequences

- A crate added to the workspace is linted for Windows with all its targets without anybody
  remembering it; a crate that cannot build there is a fifth named exclusion, argued in the script.
- `--packages x86_64-pc-windows-gnu` lists 58 of the 62 members, so `tools/round.sh`'s "a crate you
  touched is in, or under" names nearly every crate: a round touching any crate but the four owes
  the gnu lint.
- The cost is the Windows job's lint step; before, 4 min 55 s in run 48325464559 with a warm cache.
  The first run under this decision states the new figure in the record that reads it.
