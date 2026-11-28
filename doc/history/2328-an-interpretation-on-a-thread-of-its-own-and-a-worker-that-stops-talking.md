# 2328 — An interpretation on a thread of its own, and a worker that stops talking

Worktree `pdf-viewer-audit`, branch `round-2328`, on main at `40c8e11d1`. Review 2317's two high
findings and G2's medium one, each test first and seen to fail on main's code.

- **C01** (ADR 3941). `pdf-transform/tests/nested_pools.rs`: 64 pages, each 60 forms deep ending in
  a transparency group drawing a JPEG of its own, on a two-thread pool. On main the outputs of one
  thread were opened 18 485 648 bytes apart at a 256 MiB stack, and the child died of a stack
  overflow at 2 MiB; the DCT decode's `rayon::yield_now` is the trigger. ADR 3912's hypothesis
  holds. `pdf_model::own_threads::map` runs items on scoped threads of 2 MiB; the render plan,
  `read_corpus` and `safedocs survey` use it, and the transform worker's reservation counts the
  stacks. After: spread 0, no overflow in twenty passes. A pool-thread caller helps the pool while
  it waits, because blocking deadlocks an outer `par_iter` of `apply`s.
- **ADR 3942**: a divided page's pieces still run on the pool; left, with its trigger.
- **C02** (ADR 3943). `stream-witness` started under a `-mute` link greets, `dup2`s descriptor 1
  onto standard error and reads forever. On main a cancel did not return in 1 s. `reap` now takes
  the child out of the lock, kills, then waits. A first form closed a duplicated descriptor after
  the confinement and died of `SIGSYS`: `OwnedFd`'s drop asks `fcntl(F_GETFD)` in a debug build.
- **C03** (ADR 3944). A unit test with a script that greets and becomes `sleep`: on main the
  canceller was not handed over within 1 s. `Confined` keeps the canceller and the confinement
  outside the wire's lock.
- Left: pieces (ADR 3942); `pdf-sandbox`'s `died()` waits without a kill; the corpus tests 2317's
  census lists that interpret inside a `par_iter`.
- Trap: a thread started inside a confined worker may not be *named* — `Builder::name` is a
  `prctl` the filter kills for (`pdf-transform`'s `confined` test died of `SIGSYS` until the name
  went).

**Gates.** Over `-p pdf-model -p pdf-transform -p render-cpu -p confined-transport -p
viewer-confined -p pdf-vfs -p stream-witness -p conformance -p safedocs`: fmt exit 0; clippy `-D
warnings --all-targets` exit 0; `pdf-sandbox --bins` exit 0; nextest `--lib --bins --tests` (all
but conformance) 5233 of 5233 passed, exit 0, no difference from `expected-failures-current.json`;
rustdoc of the six touched crates exit 0 each; `fuzz` `cargo check --bins` exit 0; `cargo test -p
conformance` exit 0 after this record. Launch: 36 figures banded, 0 outside. Turn: 33 judged, 2
outside, exit 101; a second run of the same tree under the clock lock 33 judged, 0 outside, exit 0.
The turn path reaches none of the changed code (`own_threads` is called only by batch loops).
