# 5081 — `--confined` is a switch until CI has printed through it, and what is open is said

Session 2609. Status: **accepted**. RFC 0017 section 4.4; `doc/todo/35`; ADRs 4521, 5077 to 5080.

## Context

The worker is built and its two layers are written against Microsoft's documentation, but this VM
cannot run Windows; CI's `windows-latest` is the first place the job object and the policy meet a
real system. A default that has never printed would put the whole print loop on an untested path,
and a line that claimed confinement the system declined would break principle 3's promise.

## Decision

1. **`--confined` is opt-in in this round**, as the GTK window's confined worker was first
   (record 2600). Without it the line is RFC 0017 section 4.4's stated loss, which now names the
   switch.
2. **The confined line is built from what was found** (`Installed::sentence`): the job object's
   ceiling where the broker holds the worker in one, win32k where the worker read it back refused,
   and **always** that the file system and the network are not closed — no `AppContainer` and no
   restricted token yet. A layer that did not install is said as not installed with its reason.
3. **Making `--confined` the default** waits on CI's "Confine the print worker and print through
   it" step passing on `windows-latest`; it is the next step in `doc/todo/35`, with the
   `AppContainer` (no capabilities: `CreateAppContainerProfile`, `SECURITY_CAPABILITIES` through
   `PROC_THREAD_ATTRIBUTE_SECURITY_CAPABILITIES`, the worker's executable granted to the container's
   SID, its pipes passed by `PROC_THREAD_ATTRIBUTE_HANDLE_LIST`) and the restricted token after it,
   each its own tested step.

## Consequences

The report never says more than is installed. A Windows user who wants the worker today passes
`--confined`; the C ABI stays in-process (ADR 5077).
