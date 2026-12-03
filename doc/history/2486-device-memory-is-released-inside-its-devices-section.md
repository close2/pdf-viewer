# 2486 — Device memory is released inside its device's section

2026-12-03. Worktree `pdf-viewer-lane5`, branch `round-2486`. Subject: audits 2475 and 2479's
device memory freed outside the GPU lock's lifetime section (2475-R01, R08; 2479-K01, K02, K10),
then `render-gpu`'s scripted RX 580 run (2479-K14).

- **R01, K01** (ADR 4313): the device's lifetime section is shared (`Arc`), and
  `raster_gpu::InSection<T>` keeps a value inside it, value released first. The section ends with
  the last share: the device's, a `Presenter`'s, or an `InSection`'s. Every owner keeps its device
  memory that way: the rasterizer's slot and video pass, each window lane, `VideoSink`, the `Window`'s
  six texture fields, `Link`'s receiver and the render thread's channels, and the confined host's
  equivalents. Field order no longer decides a free.
- The instrument: `gpu_lock_hook.rs` reads the Vulkan allocator's live allocations when a watched
  device's section ends. `render-raster/tests/device_memory_in_section.rs` and `viewer-device`'s
  thread test compare that with afterwards. With the defect planted back (a share that is not the
  device's), all three fail: K01's 8 allocations and 1 254 960 bytes at the end against 2 and
  524 496 after. The control, a texture freed after the device, is seen.
- **R08, K10** (ADR 4316): `layer_texture` returns `Result`, refuses a side past the adapter's
  by name before asking, and creates inside error scopes. A frame whose pair is refused lands with
  `refused` and keeps the window's picture. The sharp pass past half the side is silent to the
  device too.
- **K02** (ADR 4317): `gpu_lock::HeldDevice` carries vello's hold into the five tests' closures.
- **K14** (ADR 4314): the suite under `tools/hang-capture.sh --command`: 49 of 50, no hang, clean
  kernel log. The one failure is the script's radeon-only ICD (no software adapter). Alone with both
  ICDs, `hardware_and_software_adapters_agree_exactly` passed, not vacuously.

**Gates.** fmt `--check`: exit 0. clippy `-D warnings --all-targets` over `raster-gpu`, `raster`,
`render-raster`, `render-gpu`, `quorra-draw`, `viewer-device`, `viewer-host`, `viewer-ui`,
`viewer-gtk`, `viewer-qt`: exit 0. nextest `--lib --bins --tests` of those but `render-gpu` (its run
is the script's) under `xvfb-run -a`: 1926 passed, 18 skipped, exit 0; no expected failure.
rustdoc `-D warnings --document-private-items`: exit 0. `cargo test -p conformance`: exit 0 after
the record and ADR 4314's status were fixed. `state.sh launch`: 37 figures banded, 0 outside.
`state.sh turn`: 36 banded, 2 outside, not yet cleared by an A/B.

Ledger: no clause touched.
