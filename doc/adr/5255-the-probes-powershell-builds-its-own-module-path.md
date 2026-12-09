# 5255 — The probe's Windows PowerShell builds its own module path

Session 2631. Status: **accepted and built** (`examples/confinement_probe.rs`'s
`administrators_only`). ADR 5239; CI run 48180885850; trap 336.

## Context

ADR 5239's probe writes its file's access list through the system's Windows PowerShell 5.1
(`Set-Acl`, then `Get-Acl` to read it back). CI run 48180885850, the first to run it on the runner,
failed both `administrators` probes: 5.1 found `Set-Acl` in `Microsoft.PowerShell.Security` and
could not load the module. The step that runs the probe is a `pwsh` step; PowerShell 7 puts its own
module directories in `PSModulePath`, the probe's child inherited them, and 5.1 met 7's copy of the
module first. The notebook, where the probe held, runs it from `cmd`.

The rest of that step held: the ungranted copy was refused by name, the granted copy's starts were
read, `start_band` passed, and the confined print printed.

## Decision

The probe starts Windows PowerShell with `PSModulePath` removed from its environment. Windows
PowerShell then builds the module path it builds for a fresh session — the user's, the program
files' and its own `System32` directory — and loads its own module whatever started the probe.

## Consequences

- The probe's list is written by the module the probe names, from a `pwsh` step or any other.
- The same holds for any later call this tree makes to `powershell.exe` from a process PowerShell 7
  may have started (trap 336).
