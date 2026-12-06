# 4750 — A missing worker program fails a test at once, by name

Session 2567. Status: **implemented**. Context: trap 10 (the sandbox worker is a separate binary), ADRs 0557 (every
sandboxed gate checks for its worker), 4553 (the window's conversion in `quorra-transform-worker`).

## The defect

Cargo builds a package's own binaries for its integration tests and never another package's. `pdf-media-worker`
and `quorra-transform-worker` are other packages' programs to every window test that plays a sound, shows a clip or
converts a document, in `viewer-host`, `viewer-gtk`, `viewer-qt`, `viewer-ffi` and `viewer-ui`. Their production
path already says a missing program in a sentence naming its build command (`MediaError::Start`, the converter's
last line), but it says it to the window, asynchronously; the tests wait for a picture, a heard sample or a written
file, and heard nothing until their own deadline — 30 s in `viewer-host`, 120 s in the windows. Records 2562, 2563
and 2565 each read 6 to 62 such failures before building the two programs.

## The decision

1. **One check, in `tools/conformance/test-support/worker_programs.rs`**, included by `#[path]` as the GPU hook is:
   `require(&MEDIA)` or `require(&TRANSFORM)` returns the program's path or panics at once with its name, the
   executable it was searched beside, `cargo build -p <package> --bins` and the variable that names it instead. The
   search is the production one — the variable, then `pdf_sandbox::beside::program`'s places — so the check cannot
   find a program the window would not, nor miss one it would. `pdf-sandbox` becomes a dev-dependency of
   `viewer-host`, `viewer-gtk` and `viewer-qt`; it was already in their graph.
2. **Every test that spawns one calls it first**, in the helper all its tests go through where one exists:
   - `viewer-host`: `played_sounds`, `play_parameters`, `rendition_operations` and `played_video`'s player helpers,
     and the four tests that build `Sounds` or a `Player` of their own (media); `archiving::runner::tests`' two
     conversions and `a_worker_that_leaves_a_mark` (transform);
   - `viewer-gtk` and `viewer-qt`: `shown_here`'s `a_window_of`, `played_here`'s three tests that decode a sound
     (the missing-helper test among them: the sound is decoded before the helper is asked for), and
     `archive_in_the_worker`'s test;
   - `viewer-ffi`: `picture_tests`' `a_window_over` and its poster test (media), and `archive_tests`' test
     (transform);
   - `viewer-ui`: the six clip tests and the conversion test of `window/headless.rs`.
3. **The names cannot drift.** `viewer-host`, which depends on both packages, holds the check's program names and
   variables equal to `pdf_media_worker::WORKER_PROGRAM` and `pdf_transform::confined::WORKER_PROGRAM` and their
   variables (`the_workers_a_test_requires_are_the_ones_their_packages_name`).

Not routed, and why: `quorra-sound` is spawned by no test that runs by default — every sound test hands the player
a recording sink, and `audio_in_use` (ignored) writes its own; `viewer-ffi`'s C-program test builds the transform
worker itself through `cargo_artifacts.rs`; the worker packages' own tests use `CARGO_BIN_EXE_*`, which Cargo
builds. The tests that open a window without decoding (a host that draws no pictures, a sound handed to this
machine's player) do not call it, so they still pass with the programs unbuilt.

With both programs unbuilt, the 64 tests of that set that need one failed in 0.5 s together, each naming its
program and build command; a first pass that had missed nine of them took 120 s, seven of the nine each waiting
its whole 30 s or 120 s deadline.

The cost is one line per test and a dev-dependency line in three manifests; the alternative — the tests watching
the window's status for the production sentence — would have each test learn every way a window says it could not
start a worker, which is the window's to say and not the test's.
