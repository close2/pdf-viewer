# 5310 — The platform lint names every dependency whose source names a platform

Session 2638. Status: **accepted and built** (`tools/platform-check.sh`). ADRs 4537, 5285.

## Context

`confined-transport`'s tests carried two imports unused on Windows — the one test that used them is
`cfg(unix)` — and every gate passed: Linux's tier 1 compiles the `cfg(unix)` half, and
`tools/platform-check.sh --lint` runs Clippy with `--all-targets` over its named packages only.
`confined-transport` was not named; it was compiled as a dependency of `pdf-transform` and
`viewer-confined`, and a dependency is compiled as a library, never with its tests. So no target's
lint ever saw the crate's Windows test code, and the same was true of every other dependency.

## Decision

The list names, beside the shipped packages, every workspace crate they depend on whose source
names a platform `cfg` (`unix`, `windows`, `target_os`, `target_family`): `confined-transport`,
`inherited-descriptors`, `pdf-media-worker`, `pdf-model`, `pdf-script`, `pdf-script-worker`,
`pdf-syntax`, `quorra-sound`, `render-raster`, `viewer-accessibility` and `viewer-display-link`. A
crate with no such `cfg` compiles the same for every target, and Linux's tier 1 holds it. Widening it
found one more: `pdf-model`'s `gwg_output_suite` held a constant only its Unix half reads.

`viewer-host` is the one left out: its tests use `rustix`'s file and pipe calls and the standard
library's Unix permissions without a `cfg`, so they do not compile for Windows at all — a test
suite Unix's alone, named in `doc/todo/35` rather than hidden in the list.

## Consequences

The Windows and macOS lints compile those crates' tests too, which costs the gnu lint about 80 s
warm on this machine. A new dependency with a platform `cfg` is added here by hand; the rule is the
comment above the list.
