# 5526 — CI runs the confined workers' tests on Windows

Session 2665. Status: **accepted and built** (`.github/workflows/ci.yml`'s `platforms` job). ADRs
5285, 5309, 5389, 5429, 5477.

## Context

Windows starts five confined workers in their AppContainers — the confined window's page worker,
the transform suite's, `pdf-vfs`'s, the media worker and the projection's — and the hosted Windows
runner ran none of their suites: they open the specifications, which were a secret no step of the
`platforms` job fetched. Only the notebook ran them, by hand, a round at a time.

Two obstacles. The specifications are a private submodule behind tracked links (ADR 5429), and
Git for Windows writes a tracked link as a file holding its target's name unless `core.symlinks` is
set: the notebook's 25-byte texts failed 22 of `viewer-confined`'s tests with "no %PDF- header"
(record 2654). And `pdf-projfs`'s `projected` tests need the optional feature `Client-ProjFS`, off
on the hosted image (record 2659).

## Decision

The Windows row of `platforms` sets `core.symlinks` before its checkout — the runner's account may
create links — and checks the specifications out with `SPECS_DEPLOY_KEY` as `test` does, then
proves two links open as PDFs. It turns `Client-ProjFS` on with `Enable-WindowsOptionalFeature
-NoRestart`, printing whether a restart was asked and failing unless the feature reads `Enabled`.
Then one `cargo test --no-fail-fast` over `viewer-confined`, `pdf-transform`, `pdf-vfs`,
`pdf-media-worker` and `pdf-projfs` runs `confined`, `video`, `projected` and `provider`, in the
build directory the job already grants to ALL APPLICATION PACKAGES; one invocation, so that one
feature set builds their graph. macOS is unchanged.

## Consequences

- Each Windows confinement's suite is run at every push, not when a round reaches the notebook.
- The Windows job reads a secret it did not: a pull request from a fork cannot run it, as it
  cannot run `test`.
- Whether the feature turns on without a restart on the hosted image is read by the first run's
  step, which says so in its log; the notebook's did (record 2659). Should it not, the projection's
  tests leave this job by name and Q2160 carries the reason.
- On the notebook (i7-3540M, MSVC, debug, as CI builds) the step's command passes 85 tests, 2
  ignored, in 996 s with its build, while another build shared the machine; CI's figure is its
  first run's.
