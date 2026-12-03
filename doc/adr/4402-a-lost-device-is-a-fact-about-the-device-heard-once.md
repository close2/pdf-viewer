# 4402 — A lost device is a fact about the device, heard once

Session 2516. Status: **accepted**. Context: review 2479, finding K03; ADRs 1821 and 1968 (refusals
kept by frame and by lane); `crates/viewer-device/src/renderer/{lanes,device,window,retained}.rs`,
`crates/render-raster/src/present.rs`. It cites no clause.

## The defect

A lost device was kept as a fact about neither the frame nor the lane, so every frame asked it again,
then drew the whole page on the processor, then sent that picture back through the same lost device,
which refused it too. `a_lost_device_is_asked_once` destroys the device under a headless renderer
(run once under `tools/hang-capture.sh`; no kernel entry, the probe answered). On main both frames
were tried, and the error the first carried was not `DeviceLost` at all but "the sizing readback did
not map" — the loss reaches a caller through whatever call meets it.

## The decision

- `QuorraWindowRenderer` registers wgpu's device-lost callback and keeps its first account;
  `device_lost()` answers it. The renderer asks the device, never the error, after a refusal.
- `Kept::Device` joins `Kept::Frame` and `Kept::Lane`: `remembered` classes `DeviceLost` so, both
  refusal records (the window's and the render thread's) keep it, and it answers every frame of any
  pages under any lane.
- A frame under a lost device asks neither the device nor the processor — the processor's picture
  can reach the window only through the device — and carries one sentence as its refusal. The window
  then asks for no frame: the loss is said once.

## What is not done

The finding and the brief ask for one rebuild. A window's device holds the window's surface, and the
renderer is built by the host from the window handle; rebuilding means the host making a new
renderer, which this round did not build. Until then the window says that it cannot draw again until
it is restarted, which is true.
