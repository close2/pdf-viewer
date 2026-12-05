# 4617 — CI drives the print job from C on Windows and reads its print back

Session 2548. Status: **accepted**. Record 2544's left item 1; RFC 0017 section 4.1; ADRs 4528,
4586.

## Context

`c/print_a_job.c` drove `quorra_print_*` on Linux only, where a queue is never there (status 7).
The ABI's Windows half — a named queue, the spool, the wait — had been exercised only through
`quorra-print`, a Rust shell over the same library, so no C caller had yet put a job on a queue.

## Decision

1. **The program takes an optional fifth argument, a printer.** Given one, its queued job names
   it, is spooled (`_set_package_only(false)`) and is waited for (`_set_wait(120)`, ADR 4543);
   without one it is the job Linux runs, status 7, unchanged.
2. **The `print-windows` job builds `viewer_ffi.dll`, compiles the program with the runner's
   `clang` under the Linux test's own flags** (`-std=c11 -Wall -Wextra -Werror`, plus
   `_CRT_SECURE_NO_WARNINGS`, the C runtime's deprecation of `fopen`), links the import library,
   and runs it against a "Microsoft Print To PDF" queue on a file port of its own, as ADR 4528's
   fixtures are. The step requires the lines the Linux test requires of the package-only half, and
   `queued: exit 0` with the report's `/NumCopies` line for the Windows half.
3. **`printed_check vector-page.pdf <print> 1` reads the print back**: one copy, because no copy
   count is set and a silent job does not take the fixture's `/NumCopies 2` (ADR 4546).

## Consequences

A change to the ABI's spool or wait path is now exercised from C on the system it serves. The step
adds the DLL's release build to the job; the job's ceiling stays thirty minutes until a run
measures the addition.
