# 5157 — The print worker is created with win32k refused, and is a program of its own

Session 2619. Status: **accepted and built** (`abi::confine::start`, `confined::Confined::start`,
the `quorra-print-worker` program). RFC 0017 section 4.4; supersedes ADR 5079's decision 1 (its
decision 2, the read-back, stands). ADRs 5078, 5081.

## Context

CI runs 48107000695 and 48109912868 answered ADR 5079's open question: `SetProcessMitigationPolicy`
for `ProcessSystemCallDisablePolicy`, called by a worker that had already loaded `user32.dll`,
failed with `ERROR_WRITE_PROTECT` (HRESULT 0x80070013), and the probe's `CreateDCW` was given a
device context ("device: DID NOT HOLD"). Microsoft documents the other route:
`UpdateProcThreadAttribute`'s `PROC_THREAD_ATTRIBUTE_MITIGATION_POLICY` with
`PROCESS_CREATION_MITIGATION_POLICY_WIN32K_SYSTEM_CALL_DISABLE_ALWAYS_ON`, "The Win32k system call
disable policy"
(<https://learn.microsoft.com/windows/win32/api/processthreadsapi/nf-processthreadsapi-updateprocthreadattribute>),
given at `CreateProcessW` in a `STARTUPINFOEXW`. A program given it that imports `user32.dll` or
`gdi32.dll` cannot start, because their initialisation is itself a GUI system call.

## Decision

1. **The broker creates the worker with the policy on.** `CreateProcessW` with
   `EXTENDED_STARTUPINFO_PRESENT` and an attribute list holding the mitigation policy and
   `PROC_THREAD_ATTRIBUTE_HANDLE_LIST` (the three pipe ends, so no other handle is inherited);
   `CREATE_SUSPENDED`, assigned to its job object (ADR 5078), then resumed. No instruction of the
   worker runs with win32k open or outside the job.
2. **The worker is its own program, `quorra-print-worker`**, beside `quorra-print`, sharing the
   job's code (`bin/quorra-print/run.rs`). It never names the process's own print system
   (`PrintJob::open_with`), and `opens_device_context` finds `CreateDCW` in `gdi32.dll` at run time,
   so the probe's refused call is the only route to it.
3. **The read-back stands** (ADR 5079 decision 2): `Win32k::as_started` reads
   `GetProcessMitigationPolicy` and the hello carries what it found.

## Consequences

- **What the worker imports is checked, and it depends on the link.** A release build (fat LTO)
  of the worker, on `x86_64-pc-windows-gnu` here, imports `KERNEL32`, `ntdll`, `bcryptprimitives`,
  `msvcrt` and `api-ms-win-core-synch` only (`llvm-readobj --coff-imports`); a debug, non-LTO link
  keeps every import an object file of the `windows` crate names, `user32` and `gdi32` among them,
  and that worker would not start under the policy. CI builds release and fails the confinement
  step if `dumpbin /imports` names either library. A debug worker is therefore not a confined one;
  this is the cost, and the check is what keeps it visible.
- Run 48135688472 refused the device context under the policy and gave it to the control; a
  Windows 11 notebook did the same, the refusal being `gdi32.dll`'s own initialisation failing
  (0x8007045A) when the probe loaded it (ADR 5160).
