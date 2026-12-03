# 2502 — One hostile-shape harness, and the seven crashes from a small file

2026-12-03, worktree `pdf-viewer-lane4`, on main at `9378d567f`. Review 2498's fix group F0:
construction C8, then shape R02's seven sites.

**C8** (ADR 4325). `tools/conformance/test-support/hostile_shapes.rs` re-runs a test alone in a
child copy of its binary, under processor-time, memory and stack bounds, so an abort fails one
test. `counting_allocator.rs` is the counting global allocator: it lives in test binaries only and
holds the one `unsafe` that `GlobalAlloc` needs. Four builders make the shapes. The harness's own
tests plant an overflow, an allocation, a ceiling, an overrun and a panic. CI's fuzz runs gain
memory and time limits, and `shape-*.pdf` seeds are held equal to the builders' output.

**R02**, each with its finding's own test, seen failing first:

- N01: the loading set's length bounds load depth;
- N11: the `/W` sum is checked;
- U01: a nested `seac` stops the walk;
- U12: four walks stop at the evaluator's 513 operands;
- Q08: `MAX_MARKED_DEPTH` is named;
- B12: an XFDF frame carries its field, and the depth is bounded;
- L09: a lattice row is reserved by its bits.

ADRs 4326 to 4329. Reading for N11's shape found the `/Index` total in the same function, which
panicked the same way. It now saturates, under a test of its own.

**The lint** is not built, and ADR 4325 says why. Left: a census of the integer `sum` and `product`
sites in the reader crates; `pdf-font` unit tests cannot count memory under
`#![forbid(unsafe_code)]`.

No ledger row moved: §7.3.8.2, §7.5.8.2, §8.7.4.5.6, §14.6 and §14.9.4 were already `implemented`.
No question.

**Gates.** fmt check exit 0, and clippy `-D warnings --all-targets` exit 0, both over `-p pdf-syntax
-p pdf-font -p pdf-colour -p pdf-model -p conformance`. The worker build exited 0. nextest `--lib
--bins --tests` of that set under `xvfb-run -a` ran 4957 tests, all passed, exit 0. Its failures
are 0 against the manifest's 0, so `expected-failures-current.json` is unchanged.
Rustdoc `-D warnings --document-private-items` of the four crates exited 0. `cargo test -p
conformance --no-fail-fast` exited 0. `tools/state.sh --round 2502 launch` exited 0: 37 figures
banded, 0 outside. `fuzz` was not checked, because no public type changed.
