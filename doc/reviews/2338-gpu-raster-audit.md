# 2338 — The GPU raster path audited against the CPU oracle

A read-only audit of main at `32d903836`. It built nothing and ran no device. I worked in the
worktree `pdf-viewer-audit3`.

The audit covers the device path, which is `render-raster`'s translation of a display list into a
scene and `raster-gpu`'s encode, lanes, shaders and presentation. It is read against the CPU oracle
`render-cpu` and against ISO 32000-2 §8.5, §8.7, §8.9 and clause 11. It asks three things:

- where the device's result is derived from the specification by construction, and where it only
  matches the oracle within a tolerance;
- whether each tolerance is argued;
- whether any refusal or lane choice is silent.

The findings are in `doc/reviews/2338-gpu-raster-audit/findings.json`, ids `2338-V01` to `2338-V08`:
**8 findings, none high, 3 medium and 5 low.**

## The findings

| id | severity | one line |
|---|---|---|
| V01 | medium | The swapchain format falls back to the adapter's first format, and that may be an sRGB one. The page is then gamma-encoded twice, silently. |
| V02 | medium | The two backends meet a group's shape with the clip at its blit by different rules. `render-raster` drops `/AIS`'s `alpha_is_shape`, and the device's own proof is weaker. The device multiplies where the oracle intersects: 51 clipped groups on 8 corpus documents, by the project's own census. The comment there is out of date. |
| V03 | medium | `quorra-confined` sends a page past `WARN` to the processor and says so only in the trace. The title and the terminal say nothing. |
| V04 | low | A function shading whose program the device declines is said only in the trace in `quorra`, and is not carried at all in `quorra-confined`. |
| V05 | low | The `f16` winding target's 2048 bound is argued on the final winding, but every partial sum of the fan must stay exact. Admission does not bound the triangle count. |
| V06 | low | The corpus gate says it uses `real_pages.rs`'s bounds. Its bounds are twice as loose. |
| V07 | low | Bare or impression-only tolerances on the default lane's gates: `JUST_NOTICEABLE = 4`, `headless_quorra`'s 6%, 8 levels on press colours, and 2 or 3 levels in m6, m7 and `non_isolated_groups`. |
| V08 | low | m6's cross-adapter byte-identity test skips silently without RADV. Five function-lane tests skip with only an `eprintln`. |

**Wrong pixels on the default lane.** V02 is the one finding that is wrong pixels on the default
lane today. The clause reads unambiguously: §8.5.4 makes a group's shape "influenced both by the
clipping path in effect when each of the objects is painted and by the one in effect at the time
the group's results are painted onto its backdrop", and §10.7.4 makes that influence an
intersection of sets. The CPU oracle does that, and the device does it only where it can prove the
shape from the commands. `doc/QUORRA_FEEDBACK.md` §38.2a measured the gap and chose not to ask for
the flag. No ADR in this tree records the product as a choice with its cost. That is the gap this
finding files.

**Latent wrong pixels.** V01 and V05 are wrong pixels waiting for a condition: an adapter whose
first surface format is sRGB, or a tile of more than 2048 fan triangles over one sample. Neither
condition holds on this machine's default lane. Both break the crate's first rule: "a frame is drawn,
or it is refused".

## Derived by construction, and matched within a tolerance

These hold as derivations, and each cites its clause beside the code:

- **The stroke geometry.**
  - §8.4.3.5's miter ratio is `1/sin(φ/2)`, computed through the unit normals. Equality keeps the
    miter. The point lies at `hw / cos(θ/2)` (`raster/stroke.rs:457-469`, checked algebraically
    here).
  - §8.4.3.3's caps and §8.4.3.4's joins are wound one way, with pieces that tile (ADR 1361, 1375).
  - The thinnest line of §8.4.3.2 is one device pixel. Its miter is a bevel ("When the line width
    is zero, the miter length is zero").
  - §10.7.5's half-pixel promotion and grid fit are mirrored statement for statement from
    `pdf-render`.
- **Anisotropic strokes.** A scalar device width cannot follow §8.4.3.2's "vary according to their
  orientation", and `render-raster` admits this in so many words. Past a 1% singular-value ratio or
  a quarter-pixel width error, it expands such a stroke in path space through `kurbo`. The quarter
  pixel is stated as a choice and not a derivation (`render-raster/src/stroke.rs:893-927`, ADR 3007).
- **Images and §8.9.5.3.**
  - The filter and the area-averaging reduction are resolved per placement by the same function on
    both sides.
  - One device pixel per sample is point-sampled under §10.7.4's centre rule.
  - Textures are premultiplied before the hardware's linear tap, so a straight-alpha edge does not
    bleed.
  - The one place the hardware's interpolation precision enters is stated as such (`image.wgsl`).
- **Precision.**
  - Both backends store every intermediate as 8-bit premultiplied. The quantisation is shared, not
    the device's alone.
  - There are no `f16` colours. `f16` holds windings only.
  - The soft-mask reduction is byte-equal by construction, and tested on all 256 bytes (`reduce.wgsl`).
- **Thin marks.** The sampled lane's vanishing width is derived from the sample pattern
  (`encode/thin.rs`), and a mark below it takes the exact lane, which keeps §10.7.4's "no shape
  ever disappears".
- **The sampled lane.** This lane does not meet §10.7.4's any-pixel-touched rule, and its own
  documentation says so (`startup.rs`, ADR 0076).

Matched only within a tolerance:

- **The device lanes against the CPU lane.** m1 and m3 derive a per-pixel bound from the CPU
  reference's store count (ADR 0006). The sampled lane may differ by 96 of 255 on a curved edge,
  argued as an eighth of a pixel of grid plus a quarter of flattening (`coverage_lanes.rs:262`).
- **The window against the oracle on pages.** `real_pages.rs` sets 0.75 / 4.5 / 0.9975, measured on
  two adapters (ADR 0498), and the corpus gate is looser (V06). Everything that counts a
  "differing fraction" counts only differences above 4 levels (V07).

## The refusal path

Every `QuorraRasterError::Unsupported` and every budget refusal becomes a refused frame. The CPU
draws that frame, and both windows say so in the title and on the terminal. No `_ =>` arm in
`render-raster` drops a command, a blend mode, a shading kind, a soft-mask kind or a paint; the
refusal census read every arm.

The silences found are lane choices and partial fallbacks, not refusals:

- V03, where `quorra-confined` chooses the processor past `WARN` and says so only in the trace;
- V04, where a function shading the device declines is drawn on the processor's grid.

Others are silent by argument, and are recorded here as read rather than filed:

- the sharp pass, the prepared scene and the look drawn while a page is read each swallow a
  refusal, for "a picture nobody asked for" (`viewer-device/src/renderer/sharp.rs:80-83`);
- a singular matrix and a dash pattern past its bound are said by the interpreter, not by raster.

## The lock

`raster-gpu`'s section hook covers bring-up, each frame, each upload and the device's whole life
(ADR 2675). Nothing in a shipped host installs it (`section.rs`). The tests and gates that make
devices of their own hold `gpu_lock::Hold` around the device, decided by the adapter. Where no
adapter exists yet, they use `unless_software`, which reads both halves of ADR 2663's pin. The one
`gpu_lock_hook::install` in `viewer-device`'s sources is inside a `#[test]`. Nothing found holds the
lock around a build or a suite.

## What was read, and what was not

**Read:**

- `raster-gpu`: `lib.rs`, `section.rs`, `surface.rs`, `winding.rs`, `raster/stroke.rs`,
  `raster/grid_fit.rs`, `encode/stroke.rs`, `encode/expansion.rs`, `encode/thin.rs`,
  `encode/coverage.rs`, and the heads of `image.wgsl`, `present.wgsl`, `winding.wgsl` and
  `composite.wgsl`;
- `render-raster`: `stroke.rs`, `scene.rs`, `scene/images.rs` and `scene/groups.rs`;
- `viewer-device/src/lane.rs`;
- the confined and plain viewers' frame adoption;
- the GPU-lock test support;
- `doc/QUORRA_FEEDBACK.md` §36 and §38;
- ISO 32000-2 §10.7.

Three Sonnet censuses each read about 30 to 50 further files and wrote their working tables to the
scratch directory: one of comparison tolerances, one of texture formats and precision, and one of
refusal and fallback paths.

**Not read:**

- the compute lane's shader;
- `encode/parallel.rs`, `atlas.rs` and `resources.rs` beyond a grep;
- the shading and function lanes' arithmetic, which audit 2333 covered;
- `render-gpu` (Vello) beyond its device bring-up;
- every individual tolerance argument; the census's split of argued against bare is approximate.

**Overlap.** Reviews 2038, 2171, 2194, 2248, and 2307 to 2336 were searched for these sites, and no
finding there is filed again. 2313-S01 (texture dimensions), 2317-C04 (polls without timeout),
2327-H01/H05/H06/H07, 2333-K01 and 2248-B05 cover neighbouring ground.

## Fix groups, in order

1. **B — one shape rule for both backends (V02).** `raster_scene::GroupSpec` carries the alpha
   source that `pdf-model` already decides.
2. **A — the presented frame (V01).** Refuse or remap an sRGB surface format.
3. **C — said out loud (V03, V04).**
4. **D — lane admission (V05).** A triangle bound of 2048 per sheet tile on the sampled lane.
5. **E — tolerances argued (V06, V07, V08).** Measure first, then derive or cite.

No owner question was needed.
