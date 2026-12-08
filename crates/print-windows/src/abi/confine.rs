//! The confined worker's two Windows mechanisms (RFC 0017 section 4.4): the job object its broker
//! holds it in (ADR 5078), and the refusal of win32k's system calls it enters itself (ADR 5079).
//!
//! **The job object** (<https://learn.microsoft.com/windows/win32/procthread/job-objects>) is
//! created by the broker, given `JOBOBJECT_EXTENDED_LIMIT_INFORMATION`'s `ProcessMemoryLimit`
//! under `JOB_OBJECT_LIMIT_PROCESS_MEMORY`, and the worker is assigned to it before the broker
//! writes the document to it. `AssignProcessToJobObject`'s documentation states the order this
//! relies on:
//!
//! > Memory operations performed by a process associated with a job that has a memory limit are
//! > subject to the memory limit.
//!
//! and that what the process did before it was associated is not examined, which is why nothing
//! untrusted reaches the worker until the assignment has succeeded. `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`
//! "\[c]auses all processes associated with the job to terminate when the last handle to the job is
//! closed", so a worker never outlives the broker that holds the handle; and a process the worker
//! starts — a decoder of `pdf-sandbox` — is in the same job by default, under the same per-process
//! ceiling.
//!
//! **The system-call policy** is `PROCESS_MITIGATION_SYSTEM_CALL_DISABLE_POLICY`'s
//! `DisallowWin32kSystemCalls` (<https://learn.microsoft.com/windows/win32/api/winnt/ns-winnt-process_mitigation_system_call_disable_policy>):
//! "When set to 1, the process is not permitted to perform GUI system calls." The worker sets it on
//! itself with `SetProcessMitigationPolicy`'s `ProcessSystemCallDisablePolicy`, which that function's
//! documentation describes as one that "\[d]isables the ability to use NTUser/GDI functions at the
//! lowest layer", and reads it back with `GetProcessMitigationPolicy`, so a policy the system
//! accepted and did not apply is reported as not installed rather than assumed.

use std::os::windows::io::AsRawHandle as _;

use windows::Win32::Foundation::{CloseHandle, HANDLE};
use windows::Win32::System::JobObjects::{
    AssignProcessToJobObject, CreateJobObjectW, JOB_OBJECT_LIMIT_DIE_ON_UNHANDLED_EXCEPTION,
    JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE, JOB_OBJECT_LIMIT_PROCESS_MEMORY,
    JOBOBJECT_EXTENDED_LIMIT_INFORMATION, JobObjectExtendedLimitInformation,
    QueryInformationJobObject, SetInformationJobObject,
};
use windows::Win32::System::SystemServices::{
    PROCESS_MITIGATION_SYSTEM_CALL_DISABLE_POLICY, PROCESS_MITIGATION_SYSTEM_CALL_DISABLE_POLICY_0,
};
use windows::Win32::System::Threading::{
    GetCurrentProcess, GetProcessMitigationPolicy, ProcessSystemCallDisablePolicy,
    SetProcessMitigationPolicy,
};
use windows::core::PCWSTR;

use super::{failed, refused};
use crate::Error;

/// `DisallowWin32kSystemCalls`, the policy's first bit.
const DISALLOW_WIN32K: u32 = 1;

/// A job object this process created and holds; the last handle closed ends every process in it.
pub(crate) struct Job(HANDLE);

impl std::fmt::Debug for Job {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("Job")
    }
}

impl Drop for Job {
    fn drop(&mut self) {
        // SAFETY: the handle is the one `CreateJobObjectW` returned to `held`, owned by this value
        // alone and closed only here.
        unsafe { close(self.0) }
    }
}

/// [`held`]'s safe face: `process` assigned to a new job object that holds each of its processes'
/// committed memory to `ceiling` bytes.
pub(crate) fn hold(process: &std::process::Child, ceiling: u64) -> Result<Job, Error> {
    // SAFETY: `process`'s handle is valid while the borrowed `Child` lives, which outlasts the
    // call; `held` passes `SetInformationJobObject` a whole limit record by its own size.
    unsafe { held(HANDLE(process.as_raw_handle()), ceiling) }
}

/// [`peak_memory`]'s safe face: the most memory any process in the job has committed.
pub(crate) fn peak(job: &Job) -> Result<u64, Error> {
    // SAFETY: the job's handle is open while `job` lives; the record is written by its own size.
    unsafe { peak_memory(job.0) }
}

/// [`system_calls_disabled`]'s safe face: win32k's system calls refused to this process from now on.
pub(crate) fn disallow_win32k() -> Result<(), Error> {
    // SAFETY: the policy record is a local of the size passed with it, for both the set and the
    // read back; the current process's pseudo-handle needs no closing.
    unsafe { system_calls_disabled() }
}

/// A job object with the ceiling, kill-on-close and death on an unhandled exception, and `process`
/// in it.
unsafe fn held(process: HANDLE, ceiling: u64) -> Result<Job, Error> {
    let job = Job(CreateJobObjectW(None, PCWSTR::null()).map_err(failed("CreateJobObjectW"))?);
    let mut limits = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
    // Death on an unhandled exception ends the worker at once rather than holding it for the
    // system's error reporting, so the broker reads its death while the job is still its own.
    limits.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_PROCESS_MEMORY
        | JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE
        | JOB_OBJECT_LIMIT_DIE_ON_UNHANDLED_EXCEPTION;
    limits.ProcessMemoryLimit = usize::try_from(ceiling).unwrap_or(usize::MAX);
    let size = u32::try_from(size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>())
        .map_err(|_| refused("SetInformationJobObject", "the limit record is past 4 GiB"))?;
    SetInformationJobObject(
        job.0,
        JobObjectExtendedLimitInformation,
        (&raw const limits).cast(),
        size,
    )
    .map_err(failed("SetInformationJobObject"))?;
    AssignProcessToJobObject(job.0, process).map_err(failed("AssignProcessToJobObject"))?;
    Ok(job)
}

/// `JOBOBJECT_EXTENDED_LIMIT_INFORMATION`'s `PeakProcessMemoryUsed`.
unsafe fn peak_memory(job: HANDLE) -> Result<u64, Error> {
    let mut limits = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
    let size = u32::try_from(size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>()).map_err(|_| {
        refused(
            "QueryInformationJobObject",
            "the limit record is past 4 GiB",
        )
    })?;
    QueryInformationJobObject(
        Some(job),
        JobObjectExtendedLimitInformation,
        (&raw mut limits).cast(),
        size,
        None,
    )
    .map_err(failed("QueryInformationJobObject"))?;
    Ok(u64::try_from(limits.PeakProcessMemoryUsed).unwrap_or(u64::MAX))
}

/// `CloseHandle` on the job; a failure has no one to tell, the handle being gone either way.
unsafe fn close(job: HANDLE) {
    drop(CloseHandle(job));
}

/// `DisallowWin32kSystemCalls` set on this process, then read back.
unsafe fn system_calls_disabled() -> Result<(), Error> {
    let policy = PROCESS_MITIGATION_SYSTEM_CALL_DISABLE_POLICY {
        Anonymous: PROCESS_MITIGATION_SYSTEM_CALL_DISABLE_POLICY_0 {
            Flags: DISALLOW_WIN32K,
        },
    };
    SetProcessMitigationPolicy(
        ProcessSystemCallDisablePolicy,
        (&raw const policy).cast(),
        size_of::<PROCESS_MITIGATION_SYSTEM_CALL_DISABLE_POLICY>(),
    )
    .map_err(failed("SetProcessMitigationPolicy"))?;
    let mut read = PROCESS_MITIGATION_SYSTEM_CALL_DISABLE_POLICY::default();
    GetProcessMitigationPolicy(
        GetCurrentProcess(),
        ProcessSystemCallDisablePolicy,
        (&raw mut read).cast(),
        size_of::<PROCESS_MITIGATION_SYSTEM_CALL_DISABLE_POLICY>(),
    )
    .map_err(failed("GetProcessMitigationPolicy"))?;
    if read.Anonymous.Flags & DISALLOW_WIN32K == 0 {
        return Err(refused(
            "SetProcessMitigationPolicy",
            "the system accepted DisallowWin32kSystemCalls and does not report it set",
        ));
    }
    Ok(())
}
