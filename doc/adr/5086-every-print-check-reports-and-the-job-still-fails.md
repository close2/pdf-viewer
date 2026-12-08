# 5086 — Every print check reports, and the job still fails

Status: **accepted and built** (`.github/workflows/ci.yml`'s `print-windows` job). ADRs 4725, 5079,
5081.

## Context

The `print-windows` job's "Print the fixtures" step threw at its first failure after the fixture
loop, so a failing GDI row hid the `--route=ipp` check behind it, and the steps after it took
GitHub's default `success()` condition: "Confine the print worker and print through it" and "Print
a job from C" were skipped on every run since round 2609 added the first (runs 48039198762,
48045901807, 48068590990, 48073884458, 48080935706). ADR 5081 waits on that step.

## Decision

1. In the fixtures step and in the confinement step a check that fails records itself (`Fail`,
   printing `FAILED: <why>`) and the step goes on; the step throws at its end naming every failure.
   Only a failure that leaves the same document nothing to read skips that document's rest
   (`continue`): a print that exited non-zero has no PDF to check.
2. The check steps run `if: ${{ !cancelled() && steps.build.outcome == 'success' }}` (the C step
   also on `steps.build-c`), so each runs whatever an earlier check step said and is not run on a
   build that failed, where it could only fail again for that reason.
3. Setup stays fatal: no fixtures, no driver.

## Consequences

A red step still fails the job; nothing is `continue-on-error`. One run now answers for every
check, and the confinement probe's verdict (512 MiB in a 256 MiB job; win32k after `user32.dll`)
is read on the next run, not after the last other check is green.
