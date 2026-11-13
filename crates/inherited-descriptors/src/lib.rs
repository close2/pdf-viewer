//! A helper program's first statement: close every descriptor it inherited past standard input,
//! output and error.
//!
//! **Why a helper closes them, and why only the helper can.** A library that spawns in the parent
//! beside a helper's start — `GLib`'s `dbus-launch`, whose pipes are made without close-on-exec —
//! hands every such descriptor to a child started meanwhile, and a write end held in the child is
//! an end of file the library waits for and never gets (ADR 1907). Every parent in this tree passes
//! a helper exactly the three, so whatever else is open at `main` is somebody else's leak; in a
//! confined worker it would also be a channel the sandbox did not grant. The defect itself is the
//! library's, and the owner wants it fixed there too (`doc/questions/A430`, ADR 1945 §2).
//!
//! **Why one crate.** The close is one `unsafe` call, and each program that made it used to lift
//! `unsafe_code` for it, so every confined helper added a name to the tree's list of crates that
//! lift the denial (`viewer-qt`'s `tests/unsafe_position.rs`). The call is here once, audited once,
//! and every helper calls [`keep_only_the_standard_descriptors`] with no `unsafe` of its own (ADR
//! 3361, `doc/questions/A979`).
//!
//! **What keeps the safe signature honest** is where it is called, which the type system cannot
//! say: closing a descriptor by number is sound only while no object in the process owns one past
//! the three. `tests/callers.rs` reads every source in the tree back and asserts that each call is
//! a program's `main`'s first statement, and that nothing else names this crate but the sources
//! that map shared memory or give a decoder worker's descriptor back.
//!
//! **The second thing here is [`shared_mapping`]**, a confined helper's other `unsafe`: the slots
//! of the shared-memory ring a stream's frames cross in, read by the host and written by the media
//! worker through one mapping each (ADRs 3513, 3515). It is here for this crate's first reason —
//! a helper's `unsafe` in the one place the tree's sweep names, so that no helper lifts the denial
//! and the list does not grow — and the same test pins it: two lifts in that module, each on one
//! function, and `confined-transport` the only source that names it.
//!
//! **The third is [`give_back`]**, the close of one descriptor a decoder worker owns, without the
//! `fcntl` that `OwnedFd`'s drop asks first and the worker's system-call filter kills for: the
//! region a raster goes back in, and any stray that arrived beside it (ADR 4304). It is here for the
//! same reason, and `tests/callers.rs` names the `pdf-sandbox` sources that call it.

#![deny(unsafe_code)]

#[cfg(target_os = "linux")]
pub mod shared_mapping;

/// Closes every descriptor this process inherited past standard input, output and error (ADR 1945).
///
/// **Call it as `main`'s first statement and nowhere else.** At that point nothing in the process
/// has opened a descriptor or made an object that owns one past the standard three, so nothing is
/// left to use or close what this closes. Called later, it would close descriptors that objects of
/// the process own — what the standard library's I/O safety exists to prevent — and
/// `tests/callers.rs` fails on any call that is not in that position.
///
/// On Linux one `close_range(3, ~0, 0)`. Elsewhere it does nothing: `close_range` is Linux's, and
/// the leak it answers is a Linux library's (ADR 1945). macOS's confinement does not close them
/// either (ADR 4521), and Windows owes its own answer with its confinement (`doc/todo/35`).
///
/// # Errors
///
/// The system's error where the kernel refuses the close. A helper that could not let go of a
/// leaked descriptor says so on standard error and exits with failure rather than carry it into
/// its confinement.
#[cfg(target_os = "linux")]
#[expect(
    unsafe_code,
    reason = "closes by number the descriptors no object in this process owns (ADR 1945)"
)]
pub fn keep_only_the_standard_descriptors() -> std::io::Result<()> {
    // SAFETY: the function's contract, held by `tests/callers.rs`, is that it is `main`'s first
    // statement, before anything in this process has opened a descriptor or made an object that
    // owns one past the standard three, so no owner is left to use or close what this closes; and
    // `close_range` reads and writes none of this process's memory.
    let closed = unsafe { libc::close_range(3, u32::MAX, 0) };
    if closed == 0 {
        Ok(())
    } else {
        Err(std::io::Error::last_os_error())
    }
}

/// Closes nothing off Linux: `close_range` is Linux's, and the leak it answers is a Linux library's
/// (ADR 1945). macOS's confinement does not close them either (ADR 4521), and Windows owes its own
/// answer with its confinement (`doc/todo/35`).
///
/// # Errors
///
/// None on these platforms; the signature is Linux's, so that a caller is written once.
#[cfg(not(target_os = "linux"))]
pub fn keep_only_the_standard_descriptors() -> std::io::Result<()> {
    Ok(())
}

/// Closes a descriptor this process owns without asking the kernel first whether it is open.
///
/// `OwnedFd`'s own drop asks `fcntl(fd, F_GETFD)` before `close` where the standard library's
/// precondition checks are compiled in, to catch a double close. A decoder worker is handed one
/// descriptor a request, the region its raster goes back in, and its system-call filter admits
/// `close` and no `fcntl` (ADR 4304): dropping the descriptor would be the filter's kill. Taking the
/// descriptor by value is what makes the check redundant here, because nothing else can own it.
///
/// # Errors
///
/// The kernel's, where `close` reports one; the descriptor is released either way, as `close(2)`
/// says it is.
#[cfg(target_os = "linux")]
#[expect(
    unsafe_code,
    reason = "closes a descriptor taken by value, so no other owner exists (ADR 4304)"
)]
pub fn give_back(descriptor: std::os::fd::OwnedFd) -> std::io::Result<()> {
    use std::os::fd::IntoRawFd as _;
    let number = descriptor.into_raw_fd();
    // SAFETY: `into_raw_fd` ended the only ownership of `number`, which `descriptor` held by value,
    // so no object in this process uses or closes it after this; `close` reads and writes none of
    // this process's memory.
    if unsafe { libc::close(number) } == 0 {
        Ok(())
    } else {
        Err(std::io::Error::last_os_error())
    }
}
