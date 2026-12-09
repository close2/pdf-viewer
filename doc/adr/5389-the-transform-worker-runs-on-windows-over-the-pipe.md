# 5389 — The transform worker runs on Windows over the pipe

Session 2648. Status: **accepted and built** (`crates/pdf-transform/src/bin/quorra-transform-worker.rs`,
`crates/pdf-transform/src/bin/quorra-transform/route.rs`, `crates/pdf-transform/tests/confined.rs`,
`crates/viewer-host/src/archiving/runner/tests.rs`, `crates/confined-transport/src/link.rs`,
`crates/pdf-vfs/src/confined.rs`). ADRs 0880, 2140, 4300, 5285, 5309, 5350; `doc/todo/35`.

## Context

`quorra-transform-worker` runs the program `quorra-transform` runs, over a world that is a frame to
its broker for every file, document, descriptor and output (ADR 2140). Off Unix it answered
`Unsupported`, and `quorra-transform` parsed in its own process and said so. ADR 5350 already
started it under `Profile::Interpreter` from the archiving runner, so on Windows the layers were laid
on a worker that then read nothing; the runner's tests were Unix's until it did. Nothing in the
program itself is Unix's, but its world is: every request goes out through `confined-transport`'s
worker-side port (`exchange_with_the_host`, `send_to_the_host`), and off Unix that port was a stub
that answered `Unsupported` — the same port a drawing thread asks a font face through (ADR 0880) and a
page worker relays its progress through, both of which were silently nothing on Windows. The one
Unix mechanism, a document's descriptor sent beside its answer, has an answer the broker already
gives where it cannot send one — the bytes.

## Decision

1. **The port is one port on Unix and Windows.** Its only Unix call was `write` on standard
   output's descriptor, taken so that a frame from any thread goes out without the standard
   library's lock on standard output, which a serving thread holds for its whole loop. On Windows
   the same is had from standard output's handle duplicated into a `File` when the port is armed:
   a `File`'s write is `WriteFile` on the handle and takes no lock of the standard library's. The
   serialisation, the exchange gate (ADR 4300) and the bounds are the module's, unchanged. So on
   Windows the page worker now receives the faces its broker offers and relays its progress, as it
   does on Unix.
2. **One route on every platform.** `quorra-transform` starts the worker under
   `Profile::Interpreter` and serves it through its fences on Windows as on Unix; the in-process
   fallback is `--in-process` alone, said aloud as before. On Windows the broker sends no descriptor,
   so every document crosses as its bytes, which `pdf_syntax::FileBytes` reads as the same document.
3. **The worker's Windows half is its Unix half.** Its layers were laid on by the starter before it
   ran (ADR 5309), and `apply_for` reads them back for its greeting. Its pool is as wide as the
   machine on Windows: the one-thread default exists because `glibc` sizes its arenas from a file a
   confined Linux process is killed for opening (ADR 1804), and Windows has neither the allocator nor
   the starter that sets the limit.
4. **The tests follow.** `tests/confined.rs` runs on Windows, and its greeting test asserts every
   layer and the interpreter's 4 GiB ceiling with no shortfall. The archiving runner's tests that
   start the real worker run everywhere; the three whose stand-in workers are shell scripts, or that
   read a process under `/proc`, stay Unix's.
5. **`pdf-vfs` starts its worker under `Profile::Interpreter` too**, the profile its worker applies
   on Unix. Off Windows `start_under` is `start`, so nothing changes there; no Windows face ships
   (RFC 0003), and one that does inherits the layers rather than the bare start. No production code
   calls `Host::start` any more.

## Consequences

On the notebook (release): `tests/confined.rs` passes whole, every verb's files, report and status
the same through the worker as in the process, and the archiving runner's eighteen tests that run
there; `viewer-confined`'s `tests/confined.rs`, 40 of 40, with its page worker's port now live. The start, the warm median of 38 by `examples/worker_start.rs`, confined against unconfined
(ms), two readings: 17.51 and 17.30 against 14.69 and 14.04. Round 2643 read 10.93 and 10.91, when
the worker was a stub whose program the linker dropped; the worker now imports the sixteen
libraries `pdf-view-worker` imports, so the move is its own program and no new library. ADR 5349's
delay-load of the three a decoder's start names would take about 2.4 ms from it; it is not taken,
because a conversion's start is on no latency path and a conversion takes seconds.

A broker on Windows reads a password named by `--password-fd` from no descriptor, since
`/dev/fd` is Unix's, on either route; the archiving runner answers it from the window and is not
affected.
