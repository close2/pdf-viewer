# 4378 — A panic is status 6 under either panic strategy, by the hook

Session 2512. Status: **accepted**. Context: review 2472 finding T03; A1412 and ADR 4048 (a panic is
status 6); ADR 3812 (staged outputs are removed when a pass fails); `[profile.release]`'s
`panic = "abort"`.

`main` mapped a panic to status 6 with `catch_unwind`, and `FileSinks`' drop removed the pass's
hidden files. The installed binary is a release build, and under `panic = "abort"` neither runs.
The process died on `SIGABRT` (134) and left its `.partial` files. Both promises held only in the
dev and test builds, which unwind, and those were the builds the tests ran in.

**Decision.** `main` installs a panic hook. It keeps the default hook's message, removes every
hidden file this process staged, and exits with 6. The hook runs before the strategy is applied,
so it is the one place both builds share, and an unwinding build never begins to unwind. The
staged names are kept in a process-wide list (`STAGED_HERE`). `FileSinks` creates a hidden file
and lists it in one step under the list's lock, and removes it from the list on `discard`, the
commit and the drop. The hook holds the lock from its first removal to the exit, so a file
another thread is staging is either listed and removed or never created. The first test run
found that case: a piece staged on another thread while the hook removed the list was left
behind. `catch_unwind` is gone, since nothing is left for it to catch.

**Why not `panic = "unwind"` for this binary.** Cargo takes `panic` per profile, not per package,
so that would change every release binary of the workspace, the viewer's launch path among them.

**What is left as a killed run leaves it (ADR 4131).** A panic inside a commit can leave a `.kept`
file beside a name.

**The seam.** In a debug build only, `QUORRA_TRANSFORM_PANIC_AFTER_OPEN` panics once an output is
staged. `tests/panics.rs` drives both routes through it. A build without debug assertions says the
test is skipped.
