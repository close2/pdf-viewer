# 4060 — A confined interpreter makes threads and no process

Session 2405, a fix round. Status: **implemented**. Context: review 2387 Y06 (review 2317 C02);
ADR 0218 (the interpreter decodes its own images); ADR 0888 (`fcntl` narrowed to one command);
ADR 3525 (a probe passes only on the filter's `SIGSYS`).

## Context

The interpreter's seccomp profile admitted `clone` and `clone3` for every argument. `clone`
with only `SIGCHLD` is `fork`, so a compromised worker could leave a child holding its standard
output and error, and the host's read would never see end of file.

## Decision

`clone` is admitted only where its first argument, the flags, has `CLONE_THREAD` set (a `Qword`
`MaskedEq`): the kernel requires `CLONE_SIGHAND` and `CLONE_VM` beside it, so what passes is a
thread of the worker. `clone3` carries its flags in memory a filter cannot read, so it is
answered `ENOSYS` by a second filter (mismatch `Allow`, match `Errno(ENOSYS)`), installed before
the allow-list because installing a filter is the `seccomp` call the allow-list does not admit:
the kernel takes the most restrictive answer of every filter, and the allow-list admits `clone3`
only so that its `KillProcess` does not decide it. `glibc` takes `ENOSYS` from `clone3`
as the signal to use `clone`, so threads still start.

## Consequences

`a_confined_interpreter_starts_threads_and_no_process` (pdf-sandbox `confinement.rs`) pins both
halves: `clone(SIGCHLD)` is the filter's kill, and a thread starts and joins. A `libc` that has
no fallback from `clone3` could not start threads under this profile; glibc's has one, and the
worker dies loudly if a future one does not.
