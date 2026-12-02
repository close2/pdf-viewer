# 2479 — The window's device and the comparison renderer audited

A read-only audit of main at `6bbeafd68`. It built nothing and ran no gate. I worked in the
worktree `pdf-viewer-audit`.

`viewer-device` owns a window's graphics device. It runs the device on a thread of its own and
chooses each frame's lane. It composes on the processor and shows stand-ins between frames.
`render-gpu` is vello's backend, which this tree keeps as the cross-backend comparison. The audit
asks:

1. Is every allocation and free of the window's device made inside the device's lock, from
   bring-up to drop? This extends 2475-R01 to every owner, not only the `Window`.
2. Is each swapchain state (lost, outdated, suboptimal, occluded, timeout) handled, and is no
   refusal dressed as a retry?
3. Is the lane choice (ADR 1831) handed to the host to say, and does nothing on the launch path
   wait for warmth?
4. Is every thread joined, and does every join have an end a person would accept?
5. Is everything a page can make the device allocate bounded?
6. Does `render-gpu` still measure what its ADRs say, does it hold the GPU lock as the code's own
   lock does, and is it safe to give it the scripted RX 580 run CLAUDE.md still owes?

The findings are in
`doc/reviews/2479-window-device-and-comparison-renderer-audit/findings.json`, ids `2479-K01` to
`2479-K14`. **14 findings: none high, 6 medium and 8 low.**

## The findings

**K01, medium. Three more owners free the window's device memory after its section ends.**
2475-R01 named the `Window`'s field order. Three more owners have the same defect:
- `Window::partial` is declared after `thread`, like the four fields R01 named.
- `Link::drop` joins the render thread in its body. Its own `done` receiver drops after that.
  Every `Finished` not yet collected is freed after the device: a frame's pair, a retained page,
  a sharp texture, a look.
- The render thread's closure drops its channels after `draw_until_told_to_stop` has dropped the
  renderer. Where the loop returns early, a queued job's reused pair goes with them.
Inside the loop the order is right, because a parameter drops after the locals. `ReadBack` sends
no device handle across its channel.

**K02, medium. Five cross-backend tests release the vello device's lock as soon as it is made.**
- `dotted_rule_end`, `thinnest_line_on_every_backend`, `mitre_limit`, `dashed_close` and
  `singular_transform` build vello inside a `backends()` helper. The helper's `_vello_lock` is
  dropped when it returns.
- Vello's renders are covered only because the raster device's Lifetime holder is still counted.
  The `Vec` drops raster before vello, so vello's device is torn down after the lock is released.
- In `singular_transform`, where raster has no device, vello runs with no lock at all.
- Every device test in `render-gpu/tests` holds the lock correctly: the `Hold` is its first local.

**K03, medium. After a card reset the window asks a lost device on every frame, for good.**
- `remembered` classes `DeviceLost` as a fact about neither the frame nor the lane.
- So every frame asks the device, then the processor draws the whole page, then the upload goes
  back through the same lost device and is refused.
- Nothing replaces the device or moves the window to the processor-only composer, and no line
  says that the device itself is gone.
- This machine's card has reset before (ADR 2665).

**K04, medium. A lost surface is answered "ask again", and the host does, every tick.**
`lane.rs` says raster "has already marked the surface for reconfiguration". It has for `Outdated`
and `Timeout`, but not for `Lost` (`raster-gpu` `surface.rs:252-254`). The host redraws at once.
The window presents nothing and says nothing for as long as it is open. A unit test pins the
current answer.

**K05, medium. Vello leaves out an image its atlas cannot hold, and `render_checked` does not
see it.** The atlas is at most 8192² texels (`vello_encoding` 0.9). An image that does not fit
"isn't rendered".
- `render-gpu` sends images there at their own size.
- It also sends a target-sized image for every soft mask, drawn under `DestIn`, so a dropped mask
  erases the object it masks.
- So a target past 8192 on a side, or four masks at 4000 × 5600, comes back `Ok` with marks
  missing. That is ADR 0127's defect again, in a second buffer.

**K06, medium. Soft masks are rendered before the budget that would refuse the page.**
- `rasterize` renders every mask before `scene::build` asks `check_group_blit`, so a page whose
  cost sits inside its masks is blitted on the device before it is refused.
- A mask with no group inside it adds nothing to the demand. Yet it holds a target-sized texture,
  a read-back vector and an image, and nothing bounds how many masks a page has.

**K07, low.** `render-gpu` installs no uncaptured-error handler and never checks a target against
`max_texture_dimension_2d`. A target past the adapter's side therefore panics in wgpu's default
handler, inside a device call, instead of being refused by name.

**K08, low.** Closing a window joins the render thread without raising either interrupt. A close
during a processor draw of seconds waits for all of it, and for any job queued just before.

**K09, low.** A refused render-thread spawn becomes `thread: None` with nothing said. From then on
every `ask` is a silent no-op. `read_back.rs` handles the same refusal by name.

**K10, low.** `draw_sharp` makes a texture twice the window before checking it against the
adapter's side, though its doc names that limit as the likely refusal. The validation error
reaches the next present and is reported as the device's words about that present. This extends
2475-R08.

**K11, low.** Six `viewer-device` device tests print "skipped: no adapter on this machine" and
pass. ADR 0004 says these tests fail instead.

**K12, low.** Every look at a processor draw, four a second, and every look at page one while it
is read allocates a fresh window-sized pair. `Pair`'s own documentation argues against exactly
that. The read looks are not in flight, so page one's frame job queues behind them. This is not
measured here; the finding asks for the measurement first.

**K13, low.** `render-gpu`'s crate documentation says `viewer-ui` presents through its
`GpuContext` and shares its device. No crate depends on `render-gpu` except `render-raster`, and
there only as a dev-dependency.

**K14, low.** ADR 0004's claim that hardware and software adapters agree byte for byte rests on
one test. That test returns early on every software run and has never run on this machine's card.

## What held

- **The launch path.** The render thread is spawned by the first job, not by the window's
  creation. `ground` is one textured quad at the one moment the queue is empty, and its argument
  holds against wgpu's two `get_current_texture` branches. `split` compiles nothing, and the video
  sink compiles nothing until its first picture. Nothing waits for warmth.
- **The swapchain's other states.** Raster presents `Suboptimal` and reconfigures it next time.
  `Outdated` and `Timeout` set the reconfigure flag. `Occluded` and `Timeout` are waited out.
  `grounding` keeps a waited-out first present from sending the session to the processor.
  `Validation` names its cause from the uncaptured handler.
- **The lane choice is handed to the host whole.** `Landed` carries `chose`, `predicted`,
  `fell_back`, `known` and `refused`. `Prediction::said` writes ADR 1831's sentence. The title is
  the host's job, and 2394-U03 and 2342-H01 already cover it.
- **The device is asked before the processor keeps a page** (`forecast_at`'s
  `device_unasked`). A refused lane or frame is not asked again, and a refused upload lane routes
  the picture through another.
- **The render loop's own order.** A job always wins, and the sharp pass, the idle scene and the
  idle build each wait out their own predicted length first (ADR 1289). A closed channel ends each
  wait at once.
- **What a page can make `viewer-device` allocate is bounded by the window.** That covers pairs at
  the window's size, the sharp texture at twice it, and retained pages at `PROXY_EDGE`² with the
  host's count. Nothing in this crate sizes a texture from the document. The exception is
  `render-raster`'s `layer_texture` (2475-R08) and its caller K10.
- **`ReadBack`.** It reports a refused spawn, ends a missing device's queue, and moves only rasters
  across its channel.
- **`render-gpu`'s waits are bounded.** `drive` polls in one-second slices to a 60-second
  deadline, and `read_pixels` waits at most 60 seconds. Every test in `render-gpu/tests` takes the
  lock as its first local, so the lock covers the device's life there. `Hold::enter` refuses after
  a recorded hang (ADR 2665).

## Is `render-gpu` ready for the scripted RX 580 run?

**Yes, from its own suites, with three things done first.** The device's life is held in every
test file of the crate. The hang marker stops later tests after a reset. Every wait is bounded,
so a wedged device ends as an error. The run should:

1. take K02's five files out of the run, or fix them first: their vello teardown is outside the
   lock;
2. run under `tools/hang-capture.sh` with `PDF_VIEWER_GPU_LOCK_LOG` set, so that
   `tools/gpu-holds.sh` shows one hold for each test's whole life;
3. record `hardware_and_software_adapters_agree_exactly`'s result on Polaris (K14).

K05 and K07 are pixel and refusal defects, not hang paths. No test in the suite asks for a target
past 8192 or past the adapter's side.

## What was read, and what was not

Read directly, by line range:
- **`viewer-device`.** All of `lib.rs`, `renderer.rs`, `renderer/window.rs`, `renderer/device.rs`,
  `renderer/processor.rs`, `renderer/retained.rs`, `renderer/sharp.rs` and `renderer/as_read.rs`.
  Also `renderer/thread.rs` lines 1-370 and 478-500, `lane.rs` lines 1-265, and `renderer/lanes.rs`
  lines 1-240 and 440-661. Also `renderer/read_back.rs` lines 1-320 and 600-835, `compose.rs` lines
  250-380, `stale/canvas.rs` lines 180-214, and `renderer/gesture.rs` lines 140-175. That is about
  4,500 of about 12,000 lines.
- **`render-gpu`.** All of `lib.rs` and `soft_mask.rs`. Also `scene.rs` lines 1023-1060 and
  1385-1474, plus its outline, and `tests/headless_gpu.rs` lines 1-128 and 686-723. A script
  checked every test in `render-gpu/tests` and `render-gpu/examples` for a `Hold`. That is about
  1,400 of about 3,100 source lines.
- **Outside the two crates, to check a claim.** `raster-gpu`'s `surface.rs` lines 225-258.
  `gpu_lock.rs` lines 96-135 and 340-409. The five `render-raster` test helpers of K02.
  `viewer-ui`'s `device_frame.rs` lines 305-350, `window.rs` lines 130-160 and `composer.rs` lines
  215-240. `vello_encoding` 0.9's `image_cache.rs` and `resolve.rs` lines 505-533. ADRs 0004,
  2664 and 2675.

Not read:
- `viewer-device`: `stale.rs`, `stale/plan.rs`, `stale/placement.rs`, `stale/retained.rs` past its
  sizing, most of `stale/canvas.rs` and `compose.rs`, `renderer/lanes/sample.rs`, `lanes.rs` lines
  240-440, `read_back.rs` lines 320-600, and the test modules `stale/tests.rs` and
  `lanes/view_tests.rs`.
- `render-gpu`: `scene.rs` outside the ranges above, and `shading.rs`.
The unread `stale` modules are the processor-side placement of stand-ins. They hold no device
handle, so questions 1, 2 and 5 do not reach them. Question 4 reaches them only through
`canvas.rs`'s scoped threads, which were read.

No subagent was used.

## Overlap with earlier reviews

- **2475.** R01 is extended by K01, not filed again. R08 is extended by K10. R07, the video
  conversion's raw wgpu calls, is not filed again.
- **2317.** C05, the compose watcher loop's end, is not filed again. C04, raster's unbounded waits,
  is the same class as K03's waits but a different defect: there the wait is bounded, and the
  device is asked again forever.
- **2394 and 2342.** U03 and H01 cover the title. This review only confirms that `Landed` carries
  what the title needs.
- **2364.** D13 (two wgpu stacks in one build) is the reason K13's documentation matters, and is
  not filed again.
- **2338.** V01 (the swapchain format's fallback) is `raster-gpu`'s and not filed again. K04 is the
  `Lost` arm, which V01 does not name.

## Fix groups, in order

1. **C — device and swapchain states (K03, K04).** These two are the hang-and-reset paths a person
   meets. A lost device or a lost surface leaves the window asking for ever.
2. **B — the comparison renderer's lock and its scripted run (K02, K05, K06, K07, K14).** K02
   before the RX 580 run, then the run with K14's record. K05 and K06 are the comparison's
   honesty and its budget.
3. **A — the device's section (K01, K10).** Fixed with 2475-R01 and R08, in the same round, against
   the same recording-hook test.
4. **D — threads and their ends (K08, K09, K12).** K12 is measured first.
5. **E — tests and documents (K11, K13).**
