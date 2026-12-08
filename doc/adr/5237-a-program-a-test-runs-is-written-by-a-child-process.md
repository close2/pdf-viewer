# 5237 — A program a test runs is written by a child process

Session 2629. Status: **accepted and built** (`tools/conformance/test-support/runnable.rs` and
every test that writes or copies a program and runs it). Principle 1; trap 335.

## Context

CI run 48159292432 failed `quorra-sound`'s `a_helper_the_loader_refuses_is_said_as_a_missing_library`
with `ExecutableFileBusy`. The test wrote a stand-in script with `std::fs::write`, set its mode and
ran it. Linux refuses `execve` of a file any process holds open for writing, and one did: libtest
runs a binary's tests on many threads, a `fork` on another thread during the write copies the
writing descriptor into a child, and the child holds it until its own `exec` closes it
(rust-lang/rust#114554). Built and run at `--test-threads 64`, the `pipe` binary failed this way in
20 of 2 000 runs. nextest runs each test as a process of its own and never shows it; `cargo test`,
which CI's job ran, does. A flaky test is a defect.

## Decision

1. **A program a test runs is written by a child process.** `runnable::write_runnable(path, bytes)`
   writes the bytes to a staging file beside the program, which nothing runs, has `cp` create the
   program from it, removes the staging file and sets the mode `0o755` by path. The only descriptor
   that ever writes the program is `cp`'s; no thread of the test process can copy it, and it is
   closed when `cp` has exited, before the function returns. So the run cannot find it busy,
   whatever the other threads do.
2. **A retry on `ETXTBSY` is rejected.** It makes the loss rarer and leaves a test that can still
   fail on a loaded machine; the construction above has no window to retry over.
3. **Running the script through `sh path` is rejected** for the same sites: the code under test is
   what runs the path (`Helper::spawn`, a portal, a worker), and a test that changed how the program
   is started would no longer test the code's start.
4. **Every site in the tree takes it**: `grep -rn "set_permissions" --include=*.rs crates tools`
   for a mode `0o7..`, and `std::fs::copy` of a script that is then run (`tools/batch.sh`'s copy of
   `bounded.sh` in `conformance`'s `batch.rs`). The one site in `viewer-confined/tests/confined.rs`
   is left for the merge, because a round beside this one is editing that file.

## Consequences

- The `pipe` binary at `--test-threads 64`: 20 of 2 000 runs failed before, 0 of 7 000 after.
- A test that writes a program needs `cp` on the machine, which every Unix runner has; the helper
  is `unix`-only, as every site already was.
