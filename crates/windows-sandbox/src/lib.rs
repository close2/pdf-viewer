//! The Windows calls a confined worker needs and the crates that start one cannot make
//! themselves, each behind a safe function (ADR 5285).
//!
//! **Why a crate of its own.** `pdf-sandbox` decodes untrusted images and is
//! `#![forbid(unsafe_code)]`, which `CLAUDE.md`'s third principle makes a compiler fact for every
//! crate that touches PDF bytes; on Linux the calls its confinement needs are wrapped by crates
//! written for the purpose — `landlock`, `seccompiler`, `rustix` — and on macOS by
//! `darwin-sandbox`. Windows has no such crate for the layers here, and the print worker's
//! were bound inside `print-windows`, which `pdf-sandbox` cannot depend on: `print-windows` reads
//! a document through `pdf-model`, which depends on `pdf-sandbox`. So the layers moved here, and
//! both starters call the same functions: `print-windows`' broker for `quorra-print-worker`, and
//! `pdf-sandbox` for `pdf-sandbox-worker`. This crate reads no PDF byte and holds no state.
//!
//! - `start`: a program created suspended — win32k's system calls refused from creation, in an
//!   `AppContainer` with no capability, under a restricted token made one with the container's —
//!   held in a job object with a committed-memory ceiling, and only then resumed.
//! - The read-backs a started process asks of itself: `win32k_refused`, `in_app_container`,
//!   `token_is_restricted` and `job_memory_ceiling`, so that a layer asked for and not applied
//!   is reported as missing rather than assumed (ADR 5079).
//! - The probes a test asks of a started process: `enables_privilege` and
//!   `opens_device_context`.
//! - `token_is_elevated`: whether this process holds an administrator's full token, which a
//!   one-time install step that turns on a Windows feature asks before it asks Windows (ADR 6790).
//! - `container_may_run`: whether a program's own access-control list lets a container run it
//!   (ADR 5197).
//! - `SharedSection` and `SharedView`: a stream's ring on Windows, an unnamed section the host
//!   makes and reads and hands the worker with the rights to map it and no other (ADR 5390).
//!
//! On every other platform the crate is empty but for [`CallError`].

// Denied here and admitted only in `windows`, so that `unsafe` cannot spread past the calls
// without a second `expect` saying why.
#![deny(unsafe_code)]

#[cfg(windows)]
#[expect(
    unsafe_code,
    reason = "each Windows call is an `unsafe fn` of the `windows` crate; this module is the only \
              place they are made, and each is behind a safe function (ADR 5285)"
)]
mod windows;

#[cfg(windows)]
pub use windows::{
    Job, Layers, NotStarted, SharedSection, SharedView, Started, container_may_run,
    enables_privilege, exit, exited, in_app_container, job_memory_ceiling, opens_device_context,
    peak, process_id, start, token_is_elevated, token_is_restricted, win32k_refused,
};

/// A Windows call that failed, with its `HRESULT` and the system's message for it, or a call
/// that succeeded with an answer this crate cannot use, worded here with a code of zero.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("{call} failed: {message} (HRESULT {code:#010x})")]
pub struct CallError {
    /// The Windows function that failed.
    pub call: &'static str,
    /// Its `HRESULT`, as the bits Windows returns; zero where this crate states the refusal.
    pub code: u32,
    /// The system's message for it.
    pub message: String,
}
