//! A program a test writes and then runs, written by another process so that the run cannot find
//! it busy.
//!
//! Linux refuses to execute a file that any process holds open for writing (`ETXTBSY`, "Text file
//! busy"). A test that writes a script with `std::fs::write` closes its descriptor before it runs
//! the script, but a test binary runs its tests on many threads, and another thread's `fork` in
//! between copies every open descriptor into a child that holds them until it reaches `exec`. If
//! that `fork` falls inside the write, the child holds the script open for writing for a moment,
//! and the run fails. Close-on-exec does not help: the descriptor is closed at the child's `exec`,
//! not at its `fork` (rust-lang/rust#114554). One in a hundred runs of `quorra-sound`'s `pipe`
//! test binary at 64 threads failed this way.
//!
//! So the bytes are first written to a staging file this process never runs, and the program
//! itself is created by `cp`, a child process: the only descriptor that ever writes the program is
//! `cp`'s own, no thread of this process can copy it, and it is closed when `cp` has exited —
//! before this function returns. The mode is then set by path, which opens nothing.

use std::path::Path;
use std::process::Command;

/// Writes `contents` to `program` and makes it executable by everyone (`0o755`), with no
/// descriptor of this process ever open on `program` for writing.
///
/// # Errors
///
/// Where the staging file cannot be written, `cp` cannot be run or fails, or the mode cannot be
/// set.
pub(crate) fn write_runnable(program: &Path, contents: impl AsRef<[u8]>) -> std::io::Result<()> {
    use std::os::unix::fs::PermissionsExt as _;
    let mut staged = program.as_os_str().to_owned();
    staged.push(".staged");
    std::fs::write(&staged, contents)?;
    let copied = Command::new("cp").arg(&staged).arg(program).status();
    std::fs::remove_file(&staged)?;
    let copied = copied?;
    if !copied.success() {
        return Err(std::io::Error::other(format!(
            "cp {} failed: {copied}",
            program.display()
        )));
    }
    std::fs::set_permissions(program, std::fs::Permissions::from_mode(0o755))
}
