# 5239 — The administrators probe writes its file's whole access list, and reads it back

Session 2629. Status: **accepted and built** (`examples/confinement_probe.rs`'s
`administrators_only`). ADR 5221; CI run 48170096597.

## Context

ADR 5221's `administrators` pair reads a file granted to `BUILTIN\Administrators` and `ALL
APPLICATION PACKAGES` alone: the worker under the restricted token, administrators deny-only, must
be refused, and its control under the broker's token given. The file's list was made by `icacls
/inheritance:r /grant:r` both SIDs. It held on the notebook and did not on CI's runner (run
48170096597): the restricted worker read the file, and the probe failed the `print-windows` job.

The worker was not the fault. On the notebook, with `TEMP` pointed at a directory that gives a new
file nothing to inherit, the same probe failed the same way, and the file's list showed why: a file
with nothing to inherit takes its creator's default list as explicit entries — `SYSTEM`,
`Administrators` and the logon session's SID with read and execute — and `/inheritance:r` removes
inherited entries only. The logon SID is in every token of the session, the restricted one and the
container's included, so the file was given through it. In the user's own `TEMP`, which inherits,
the same lines left exactly the two entries.

## Decision

1. **The probe writes the whole list**, protected, from one SDDL string,
   `D:P(A;;FR;;;BA)(A;;FR;;;AC)`, through the system's PowerShell (`Set-Acl` with a new
   `FileSecurity`), the path and the string passed as variables and never spliced into the script.
2. **It reads the list back and checks it** — protected, and exactly those two entries — and prints
   it on the probe's report. A list that is anything else is an error that stops the probe, so the
   pair is never judged against a file it did not describe.

## Consequences

- On the notebook the pair holds with `TEMP` inheriting and with it inheriting nothing; before the
  change it held only in the first.
- The probe needs Windows PowerShell 5.1 at its system path, which every Windows 10 and 11 install
  and every runner image carries.
