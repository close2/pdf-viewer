# 4325 — One hostile-shape harness for every bound's test

Session 2502. Status: **accepted**. Context: review 2498's construction C8 and fix group F0,
reviews 2490 to 2497, `CLAUDE.md` principle 3, trap 13.

**The decision.** A test of a resource bound runs its body through
`tools/conformance/test-support/hostile_shapes.rs`, included by `#[path]`:

- `in_a_child(bounds, body)` re-runs the calling test alone in a fresh copy of its own binary
  (libtest names a test's thread after its path, under `cargo test` and `cargo nextest` both), so
  a stack overflow or an abort fails that one test with the child's standard error, and the
  child's counts are that test's alone. A child that runs no test of the name fails the harness.
- `Bounds` holds a processor time (read from the child's `/proc/self/stat` around the body; the
  parent kills the child at four times that plus thirty seconds), a memory bound and the stack the
  body runs on.
- `counting_allocator.rs`, included beside it, is the binary's global allocator: it counts nothing
  until the child starts it, then keeps the live bytes and their peak and refuses an allocation
  past the bound, so a request for terabytes fails the test and not the machine.
- Four builders, each a function of its size: `chain`, `wide_dag`, `references` and
  `declared_without_data`, with `file` and `stream` around them.

**The `unsafe` is the allocator's, and it is in test binaries only.** `GlobalAlloc` cannot be
implemented without it. Each block forwards the caller's own `Layout` and pointer to `System`, and
no byte of a document reaches it. The library crates keep `#![forbid(unsafe_code)]`, which also
means a crate's *unit* tests cannot include the allocator: `pdf-font`'s tests use the child and
the stack bound, and assert their stack caps directly.

**Its own tests** (`tools/conformance/tests/hostile_shapes.rs`, run by `cargo test -p
conformance`): a planted overflow, a planted 64 MiB allocation, one past its ceiling, a body past
its processor time and a panic, each seen to turn (trap 13).

**The fuzz workflow.** CI's three `fuzz run` lines carry `-rss_limit_mb=2048 -malloc_limit_mb=1024
-timeout=10`, and the `document` target starts from `crates/pdf-syntax/tests/hostile/`, where one
small instance of each shape now lives as `shape-*.pdf`; `fuzz/seeds.sh` already copies that
directory. A test holds the files equal to the builders' output, and
`HOSTILE_SHAPES_WRITE_SEEDS=1` rewrites them.

**No gate for N11's shape, and why.** Clippy has no lint that sees `Iterator::sum` or `product`
(`arithmetic_side_effects` does not), and a text gate cannot tell an integer sum from a float one or
a file's numbers from lengths of slices already in memory. The A979-shaped allowlist it would need
is a hand-written reason per site, and
`grep -rn '\.sum::<\|\.sum()\|\.product' crates/pdf-syntax/src crates/pdf-font/src crates/pdf-colour/src crates/pdf-model/src`
lists the population. Reading it for N11's shape found a second site in the same function, the
`/Index` total in `read_xref_stream`, which now saturates. The rest of that list is a census for a
later round rather than a gate.
