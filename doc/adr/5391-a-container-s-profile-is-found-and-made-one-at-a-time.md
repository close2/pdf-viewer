# 5391 — A container's profile is found and made one at a time, and found again after a failure

Session 2648. Status: **accepted and built** (`crates/windows-sandbox/src/windows.rs`). ADRs 5159,
5198, 5309; CI run 48267884990.

## Context

A worker's `AppContainer` profile is found where it exists and made where it does not (ADR 5198):
`DeriveAppContainerSidFromAppContainerName` and the profile's folder first, and
`CreateAppContainerProfile` only when that finds nothing, with `ERROR_ALREADY_EXISTS` read as found.
CI's `build (Windows)` job in run 48267884990, the first on a runner that had never made the
interpreter's profile, failed one probe of `tests/confinement_windows.rs`:
`interpreter::cannot_enable_a_privilege`, its worker not created because `CreateAppContainerProfile
failed: The system cannot find the file specified. (HRESULT 0x8000ffff)`. The test harness starts
the five interpreter probes on parallel threads, each of which found no profile and asked to make
one; one of the calls made at the same moment answered neither success nor `ERROR_ALREADY_EXISTS`.
On the notebook, with the four containers' profiles deleted before each run, two runs of three
failed the same way: four and two probes, refused by `CreateAppContainerProfile` with
`E_UNEXPECTED`, and by `CreateProcessAsUserW` with `ERROR_FILE_NOT_FOUND` where a thread had found
the profile another was still making. The same can happen to a person: two workers started together
on the first run after an install.

## Decision

1. **One lookup or make at a time in a process.** A static lock is held over the lookup and the
   make together, so a later caller finds the profile the first made, and never one half made. It
   is held on every start, where the lookup alone takes it; uncontended, it costs nothing beside the
   lookup's own calls.
2. **Found again after a failed make.** Another process may be making the same profile at the same
   moment, which no lock here can see; a make that fails is followed by one more lookup, and only a
   profile that still does not exist is a failure, reported with the make's own error.
