# 4313 — Device memory is released inside its device's section

Session 2486. Status: **implemented**. Context: ADR 2675 (a device's allocations and frees are device
work, inside `DeviceWork::Lifetime`), ADR 2664 (the section hook), ADR 3093 (the code's own lock);
audit findings 2475-R01 and 2479-K01. It cites no clause and moves no ledger row.

## 1. What was wrong

`raster_gpu::Device` ended its lifetime section, and with it the hold a test or gate hook takes on
the shared adapter, when the `Device` value dropped. It declared the section last so that its own
fields freed their memory first. Its owners did not: `QuorraRasterizer` and `QuorraWindowRenderer`
declared the device before the retained scenes and the video pass, `VideoSink` was told only in a
doc comment to go first, and `viewer-device`'s `Window` declared `thread` (whose join drops the
renderer) before `shown`, `proxies`, `spare`, `sharp` and `partial`. `Link`'s `done` receiver dropped
after the join with whatever frames nobody collected, and the render thread's channels dropped after
the renderer on an early return. Each was device memory freed with no section open, which on the
RX 580 is the hazard ADR 2675 measured.

## 2. The decision: the section is shared, and memory is kept inside it

Field order is a rule every later edit can break without a word, and one host struct had six
orderings to get right. So the section is not ended by the device; it is **shared** (`Arc<Open>`):

- `raster_gpu::Device::in_section(value)` wraps a value in `raster_gpu::InSection<T>`, which holds a
  share of the section and releases the value before the share. It reads and writes as the value
  (`Deref`/`DerefMut`) and never gives it up.
- `Presenter` holds a share of its own (it may outlive the device by design).
- The section ends when the last share is released: the device's, a presenter's, or any
  `InSection`'s, on whatever thread.

Every owner now keeps what holds device memory in an `InSection`: the rasterizer's slot and video
pass, each window lane's slot, the `VideoSink`'s handles and pass, the `Window`'s medium, frame pair,
proxies, spare, sharp and partial pictures, `Link`'s receiver, the render thread's two channel ends,
and the confined host's equivalents (`viewer-ui`'s `quorra-confined`). Where they are declared no
longer matters. The only field order left that decides a free is inside `InSection` itself, two
fields, in one place.

What it costs: one `Arc` clone per kept value at construction, and `*self.field = …` where a plain
assignment used to be. A hook installed by nobody (every shipped host) makes the share an `Arc` of a
section that tells no one anything.

## 3. How a test sees it

`tools/conformance/test-support/gpu_lock_hook.rs` reads the device allocator's live allocations
(`wgpu::Device::generate_allocator_report`, Vulkan's) when a lifetime section ends, for a device a
test has `watch`ed. A test compares that with the allocations once everything is gone; any
difference is a free or an allocation outside the section. `render-raster`'s
`device_memory_in_section.rs` does so for a rasterizer with a retained scene, a video pass and a sink
that outlives it, and for a window renderer with a texture kept past it; its control plants a texture
released after the device and must see it (trap 13). `viewer-device`'s thread test drops a `Link`
with a frame and a sharp picture still in the channel. The record is the process's, so these tests
need a process each, as nextest gives them.
