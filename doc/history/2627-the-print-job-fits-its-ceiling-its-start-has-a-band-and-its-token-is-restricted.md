# 2627 — The print job fits its ceiling, its start has a band, and its token is restricted

2026-12-08, `pdf-viewer-lane4`, branch `round-2627` on `round-2624`. Record 2624's Left.

- **CI of the default** (ADR 5222): run 48159292432 (`ci/round-2624-1`) printed all 23 fixtures
  through the worker, each report naming every layer, and every check held. The job was cancelled
  at its 30-minute ceiling in the confinement step, and 48145334954 (`ci/round-2619-2`) was too. A
  `cargo build -p print-windows` inside a later step resolves other features than the first
  build's set and relinked the graph for 4 minutes and more. Every example now builds in the first
  build, and the ceiling is 45 minutes, half again the 29 the steps add up to.
- **The band** (ADR 5223): `doc/checks/print-start.toml`, one row per machine, in the launch
  path's clock rule, judged by `confined::band` through `examples/start_band.rs` over the second
  and third starts. The notebook's row comes from 15 warm starts. CI's is `none` until a run
  reaches the loop.
- **The restricted token** (ADR 5221): `CreateRestrictedToken` (`DISABLE_MAX_PRIVILEGE`,
  administrators deny-only) given to `CreateProcessAsUserW` beside the container attribute, so the
  system makes the container's token from it: one token. The worker reads both back. On the
  notebook the probe's new pairs held: `privilege` (`SeIncreaseWorkingSetPrivilege`, the one a
  container keeps) was refused and its control given, and `administrators` (a file readable by
  administrators and packages alone) was refused and its control given. The confined dry run was
  byte-identical to `--unconfined`, and `created` was 6.5–7.2 ms, as before.

**Gates.** Over `print-job print-windows pdf-sandbox viewer-ffi`: fmt 0, clippy `-D warnings
--all-targets` 0 (after the example's three lints), the gnu lint 0, gnu clippy 0, msvc clippy 0,
worker bins 0, nextest 531 of 531 (the first run 526 of 527: `unsafe_position` counted the six new
`unsafe fn`s), rustdoc private 0, fuzz check 0; conformance 101 with one failure, this line
unwritten, and its `records` test 0 alone once written. On the notebook all eleven probes held.

## Trap

A container's token keeps `SeIncreaseWorkingSetPrivilege` and drops `SeShutdownPrivilege`, and an
elevated token's owner is the administrators group, so a restricted one cannot even open itself for
adjustment. Read a token's privileges inside the container before choosing what a probe asks for.

## Left

CI's row of the band, from `ci/round-2627-1`'s starts; the dialog brokered; the C ABI's worker.
