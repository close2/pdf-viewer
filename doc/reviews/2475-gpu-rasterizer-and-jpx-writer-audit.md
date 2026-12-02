# 2475 — The GPU rasterizer and the JPEG 2000 writer audited whole

This is a read-only audit of main at `d9b86e262`. It built nothing and ran no gate. I worked in the
worktree `pdf-viewer-audit`.

The subject is two crates, each read whole:

- `render-raster`, about 8,300 lines of `src/`. Page one is drawn through it, and the window's
  device lives in it. I read it against principle 2 (*Page one goes to the GPU* and its three
  requirements), against ADRs 2664, 2675 and 3093 (the device's section and the lock), and against
  §8 and §11 where it composites.
- `pdf-jpx-write`, about 1,800 lines, never audited before. I read it against ISO/IEC 15444-1 as
  the codec it writes: Annex A's markers, B's packets and tag trees, C.2's MQ coder, D's three
  passes and Table C.2's states, and Annex I's boxes. Its callers are `pdf-transform`'s redaction
  (`redact/deep.rs`) and the archive's transcode (`archive/transcode.rs`).

To avoid filing anything twice, I checked the findings of reviews 2038, 2155, 2171, 2248, 2307 to
2398 and 2466 to 2474 that name these paths. These were already filed and are left out:

- 2313-S01: textures past `max_texture_dimension_2d`. It also records that a headless device has
  no `on_uncaptured_error` handler, so wgpu's default panics under `panic = "abort"`. That still
  holds for `QuorraRasterizer`, which `viewer-device`'s read-back lane and `quorra-draw` use.
- 2317-C04: the video conversion's untimed `poll`.
- 2338-V02: `alpha_is_shape` is unread.
- 2327-H01: an image is decoded per interpretation.
- 2248-B01, B02: since fixed by ADR 3701's `finish`.

## Findings

Thirteen findings: 1 high, 2 medium, 10 low. Each is in `findings.json`, with the failing test or
measurement a fix round takes first.

| id | severity | what |
|---|---|---|
| R01 | high | Device memory is freed after the device's Lifetime section, and the lock, has ended. Both device owners declare `device` first; the window's textures come after the render thread's join. |
| R02 | medium | Every chrome rebuild bumps the device-wide resource generation, so the page lane's retained encode is encoded again on the next frame |
| R03 | medium | The image cache key omits the grid: two images sharing one samples `Arc` share one upload |
| R04 | low | A soft mask's body is realised under the walker's knockout state and cached for every use |
| R05 | low | `evict_settled` stops at the first refused release, after removing every entry it meant to release |
| R06 | low | The video conversion's scopes do not catch an allocation failure, and a picture's size is never compared with the adapter |
| R07 | low | The video conversion is in no Frame section, so the hold log and the clock gates cannot see it |
| R08 | low | `layer_texture` takes any size, unchecked and unscoped |
| R09 | low | A tiled target reports one tile's residue, stitches a short tile silently, and its module overstates what the host holds |
| R10 | low | A refusal's message carries two runs of 22 spaces |
| R11 | low | `sampled_fill` states a CPU divergence that ADR 0150's domain clip removed, without the clause that decides it |
| R12 | low | `pdf-jpx-write`'s `around` never checks `Lsiz` against `Csiz` (A.5.1) |
| R13 | low | No test writes a second precinct: every grid is 71 x 67 or smaller |

### The device's section (R01, R08)

`raster_gpu::Device` holds its Lifetime section as its last field, "so that it ends after every
field above has released its device memory". That section is what the gates' lock hook holds for
the device's whole life (ADR 2675).

The two types in this crate that own a device put it first. Every retained scene's instance buffers
(`FrameSlot`) and every video texture and buffer (`VideoPass`) are therefore freed after the hook
has been told the device is gone. These wgpu handles also keep the wgpu device itself alive, so
the Vulkan device is destroyed outside the hold too.

`VideoSink` makes the same promise in prose only. `viewer-device`'s `Window` joins the render
thread before it drops the four fields that hold the window's textures. On the shared RX 580 this
is the class of work ADR 2675 found corrupting another process's job.

Nothing in the shipped host installs a hook, so a person's run pays nothing. Every hardware test
and clock gate does install one.

### The retained encode (R02)

ADR 0351's replay is what makes a still page cheap. Two lanes keep the page's and the chrome's
caches apart, but both release resources on one device, and that device keys every retained encode
on one generation. The chrome is rebuilt from fresh allocations on every change, and a rebuild
releases the previous chrome's entries. So a blinking caret could cost the page a full re-encode on
every frame. That is 233.8 ms of a 393.1 ms frame on the owner's document, by `present.rs`'s own
figure.

I inferred this by reading, so it is filed as a measurement first.

### The cache keys (R03, R05)

The module's ABA argument holds: every entry pins the `Arc` it is keyed by. The image key, though,
is the address of the samples, and the upload is the samples *and* a grid. Since review 2462's cut,
the confined host interns samples by their bytes, so two images with identical bytes and different
dimensions now arrive sharing an `Arc`. R05 is the eviction loop's early return: unlike
`release_all`, it leaks the rest of what it removed.

### Agreement with §8 and §11 (R04, R11)

I read the group, knockout, soft-mask, clip, crop, blend-mode and overprint translations against
§8.5.4, §10.7.4, §11.3 to §11.7 and §14.11.2.1.

- Refusals are typed and named: a non-isolated knockout group, a non-isolated group in its own
  space, a clip union, and a stroke's `/Background`.
- `own_space` draws its frames on the isolation argument §11.4.5 gives it.
- `finish` runs the passes in the clauses' order: §11.4.7, §10.8.3, the crop, the medium, then
  §10.5.

R04 is the one place the walk carries state into a body that §11.6.5.1 renders on its own. R11 is
a stale comment about an agreement that holds.

### The launch path

`render-raster` compiles nothing at bring-up:

- The video pass compiles at the first picture.
- The compute lane compiles on raster's warm-up thread, and only for a window's device.
- `detach_presenter` waits for nothing.

No probe frame and no wait for warmth were found. `options()` and `window_options()` carry their
benchmarks (ADRs 0377, 2339, 2354), as do the frame's reuse (ADR 0351) and the stroke cache
(ADR 0402).

### `pdf-jpx-write` against ISO/IEC 15444-1

I checked the following against the standard's text, field by field, and found them right:

- `SIZ`, `COD`, `QCD` and `SOT`'s fields and lengths, including `Psot` 0 for a last tile-part past
  2^32.
- Table C.2's 47 rows, `INITENC`, `CODEMPS`, `CODELPS`, `RENORME`, `BYTEOUT` and `FLUSH`.
- Table D.1's LL contexts, D.2 and D.3's sign contexts, D.4's refinement contexts, D.3.4's run
  mode, and D.7's initial states.
- B.10's bit stuffing, tag trees, Table B.4's pass codewords and `Lblock`.
- Annex I's `ihdr`, `bpcc`, `colr` and `cdef`.

Every input is checked before it is coded: the grid, `Csiz`, each depth, each sample's range and
the colour box. The output is read back sample for sample in a test. The decoder that reads it is
`pdf-sandbox`'s `hayro-jpeg2000`, a separate implementation, so the agreement is evidence rather
than a shared reading.

What no test reaches is a second precinct (R13). `around`'s reading of a producer's `SIZ` trusts
`Csiz` over `Lsiz` (R12), which the transcode's read-back contains today.

## Fix groups, in order

1. **A — the device's section (R01, R08).** Declare `device` last in both owners, give
   `VideoSink` a lifetime that cannot outlive its owner, and move `Window`'s textures before
   `thread`. Take R01's test first.
2. **B — the retained encode across lanes (R02).** Take the measurement first, then key the
   generation per lane or per resource set in raster-gpu.
3. **C — the cache keys and their exits (R03, R05).**
4. **D — transparency (R04).**
5. **E — video on the device (R06, R07).**
6. **F — the tiled path (R09).**
7. **H — the JPEG 2000 writer (R12, R13).**
8. **G — what a student reads (R10, R11).**

## Not read

- `stroke.rs` lines 400 to 830: `thin_line`, `keep_marks`, `lone_dot`, `is_view_free_line` and
  `fill_dots`. I read their entry and their cache keys only.
- `scene/fills.rs`, `scene/outlines.rs` and most of `own_space.rs` beyond its frame and upload
  calls.
- `render-raster`'s tests and examples, except `gpu_lock.rs`'s header.
- raster-gpu itself, except the section module, `Device`'s fields, `release` and the retained
  key.
- T.801 Annex M's reader-requirements semantics. `file.rs`'s `rreq` mask table is taken on its
  own citation: the JPX text is not in `doc/`.
