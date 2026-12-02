# 2478 — The display list's unread half audited

A read-only audit of main at `ea810b16a`. It built nothing and ran no gate. I worked in the
worktree `pdf-viewer-audit`.

Review 2477 audited `pdf-render`'s geometry and colour modules and listed the modules it did not
read. This audit reads those: shadings, tilings, the strip planner, the scan-conversion helpers,
the backend trait, selection and crop. It asks:

1. Is each shading type drawn as §8.7.4.5 states it, with `/Extend`, `/Background`, `/AntiAlias`
   and the domain read correctly?
2. Is a tiling's lattice and its repeat what §8.7.3 and Table 74 state?
3. Are the §10.7.4 and §10.7.5 helpers either derived or stated as choices?
4. Does the backend contract keep the three lanes to one answer?
5. Is every cost a page can drive bounded, in both memory and time?

The findings are in `doc/reviews/2478-display-lists-unread-half-audit/findings.json`, ids
`2478-E01` onward. **8 findings: none high, 3 medium and 5 low.**

## The findings

**E01, medium. A folded tiling mark can paint in the gap between cells.**
- `repeated_subpaths` drops a mark's second statement and takes the box clip off the first.
- Its proof assumes the `/BBox` tiles the plane exactly under `/XStep` and `/YStep`. Nothing
  checks that.
- Table 74 clips to the box ("These boundaries shall be used to clip the pattern cell"), and its
  NOTE 2 lets the steps differ from it.
- With `/BBox [0 0 20 10]`, steps of 20, and a cell that rules y = 0 and y = 20, every check
  passes. The rule is then drawn whole: twice its clipped ink, half of it in a gap the clip keeps
  empty.

**E02, medium. A mesh shading's paint costs triangles × area, with no bound on the product.**
- The triangle count is bounded at 2^18. The area each triangle covers is not.
- 2^18 page-sized triangles is 2.6 × 10^11 point tests in one command, on every lane.
- `backend.rs` says one command's scan conversion is O(target area), so the interrupt need not
  cut it short. A mesh is not O(target area). `/AntiAlias` multiplies the cost by 16.

**E03, medium. `clip_region` is quadratic in a clipping path's subpaths.**
- Marks are compared against the marks already kept (even-odd) and against the area subpaths, by
  nested loops with no cap.
- Each of the three backends asks it per clip per draw.
- A clip that is a grid of hairline rules costs about n²/2 comparisons.

**E04, low.** A stitching function's samples are shared equally between its intervals, whatever
their widths. A wide interval among many narrow ones gets three samples. A nonlinear subfunction
there is then some 16 levels off, against §10.7.3's 1/256.

**E05, low.** A `PatchCorners::Grid` patch is promised a whole number of steps in every lattice
cell. The budget cap is applied last, and on a mesh of more than 128 lattice patches it breaks
that promise without reporting it.

**E06, low.** `paints_nothing` is "asked here once so that the three backends answer it alike".
Only render-cpu asks it. render-gpu hands Vello the degenerate gradient. Whether Vello paints it
was not checked.

**E07, low.** `MAX_EXTENT` is said to keep a fraction of a pixel resolvable. From 2^23 upward an
f32 rounds `x + 0.5` to a whole number, so pixel centres become pixel edges. Four cast comments in
`shading.rs` repeat the claim.

**E08, low.** The strip planner's `reaching` index costs 4 bytes × 4 × threads for each
page-spanning command. A list of such commands can hold an index several times its own size, and
the list budget is the only bound on it.

## What held

- **§8.7.4.5.4's blend circles.** `blend_parameter` takes the greatest admissible root, and falls
  back to the other root where `/Extend` withdraws the first. It requires r(s) ≥ 0 (NOTE 1). Its
  internally tangent case (a = 0) is solved as the line it is. Its quadratic is in the stable form.
- **§8.7.4.5.3.** The projection `t = ((p − c₀)·d)/|d|²` is read with `/Extend` as admission,
  not as clamping. A zero-length axis paints nothing, in the CPU raster and in raster-gpu's
  shader.
- **§8.7.4.5.2.** A point outside the domain is outside the shading's bounds. The domain is
  taken by extent, whichever bound the file writes first. A cell's colour is the function at the
  cell's centre, and the target block keeps the full grid's lattice bit for bit.
- **§8.7.4.5.5.** A `/Function` mesh interpolates the parameter and then reads the ramp.
  Triangles paint in file order. The banded and serial rasterisations paint the same bytes,
  because each pixel is decided at its own centre.
- **§8.7.4.5.7.**
  - The corner order (0,0), (0,1), (1,1), (1,0) matches the control points'.
  - The bilinear mix and the cross term agree with that order.
  - Tessellation runs v outermost, so the clause's "largest v, then largest u" precedence is the
    painting order.
  - The silhouette bound (¾ of the larger second difference, over n²) and the colour bound (¼ of
    the cross term, over n_u·n_v) are derived as stated.
- **Table 77.**
  - `/Background` reaches a shading only through a pattern. It is a wash inside the pattern's
    group (§11.6.7), so coverage and constant alpha apply once.
  - `/AntiAlias` is ADR 3024's box filter. It averages premultiplied colour, and a type 1
    shading's producer, which filters itself, is not filtered twice.
- **Table 74, `/TilingType`.**
  - The snap moves each step vector by at most half a pixel and keeps the file's translation, so
    the phase stays the file's.
  - The cell's distortion is measured, and a snap past one pixel is refused.
  - Code 3 gets code 1's arithmetic. An unknown code takes code 2's, as a stated choice.
- **§8.7.3.1's copies.** `Cell::repeat` moves each command's transform, its shading's matrix, the
  clips and soft masks the cell built, and both halves of a four-component group. It leaves shared
  clips alone, found by walking the base chain (ADR 0459). Its match is exhaustive.
- **§10.7.4 and §10.7.5.**
  - `sub_pixel`, `thin_segment`, `edge` and `collapsed` each derive their shape from the clause
    they quote.
  - Putting coverage into alpha is withheld inside a knockout group (render-cpu `compose.rs`,
    §11.3.7.2 NOTE 1).
  - The anti-aliasing departure is stated as a choice (ADR 2812).
- **§11.4.7, four-component pages.** The black raster is neutral, so on it `Hue`, `Saturation`
  and `Color` return the backdrop and `Luminosity` the source. That is the clause's K rule, which
  I checked by hand.
- **Video conversion.** Every H.273 matrix the code names has the right K_R and K_B. The six
  chroma sitings are Figure E-1's.
- **Selection, crop and reach.** A selection reads the commands a copy would hold, in the same
  order and with the same indices. A cropped rectangle keeps the caller's own f32 on every edge it
  does not narrow. A stroke's cull bound grows the hull by width × mitre limit before mapping it.

## What was read, and what was not

All reads were by me. No subagent was used.

**Read whole:**
- `shading.rs` lines 1 to 2916 (all of it but the tests);
- `backend.rs` 1 to 343, `crop.rs` 1 to 127, `selection.rs` 1 to 253 and `lattice.rs` 1 to 276;
- `repeat.rs` 1 to 760.

**Read in their load-bearing ranges:**
- `strips.rs` 1 to 40 and 595 to 990;
- `sub_pixel.rs` 1 to 80;
- `thin_segment.rs` 1 to 210;
- `collapsed.rs` 1 to 30 and 925 to 1045;
- `outline.rs` 86 to 200;
- `reach.rs` 1 to 56;
- `medium.rs` 1 to 60 and 200 to 230;
- `blending.rs` 1 to 50;
- `edge.rs` 1 to 40;
- `program.rs` 1 to 150;
- `video.rs`'s code lines;
- `display_list.rs`'s `device_bounds`.

**Read outside the crate, at their call sites:**
- render-raster's shading entry and radial cone;
- raster-gpu's `shading.wgsl` 112 to 175;
- render-gpu's `brush`;
- render-cpu's `compose.rs` 80 to 130;
- pdf-model's `plan_repeated_marks`;
- pdf-colour's `breakpoints_over`.

**Not read:**
- `sub_pixel.rs` past line 80;
- `thin_segment.rs` past line 210;
- `collapsed.rs` 30 to 925 and `collapsed/stroke_image.rs`;
- `strips.rs` 40 to 595 and 990 to 1336;
- `medium.rs` past 230;
- `reach.rs` past 56;
- `blending.rs` past 50;
- `edge.rs` past 40;
- `outline.rs` 200 to 332;
- `geom.rs`;
- every test module.

About 7,500 of the brief's 13,000 non-test lines were read. The brief's "whole" was not reached
for the scan-conversion helpers, the strip planner's walk, or `geom.rs`.

## Overlap with earlier reviews

| finding here | earlier finding | relation |
|---|---|---|
| E01 | 2477-D05 | D05 is `repeat.rs`'s misattributed quotation; E01 is the fold's missing condition. |
| E02 | 2477 "Budgets" | 2477 recorded the triangle and patch counts as bounded. E02 is the area they cover, which no count bounds. |
| E06 | 2475-R11 | R11 is the sampled fill's stated divergence in raster-gpu; E06 is the degenerate gradient in render-gpu. |
| E08 | 2477-D06, 2327-H11 | Those are the planner constants' missing figures and its parallel floors; E08 is the index's memory. |
| none | 2476-C01 to C03 | Group cost was not re-audited. |

## Fix groups, in order

1. **A — drawn wrong from a valid file** (E01, E04, E05). Each starts with a failing pdf-render
   unit test.
   - E01 refuses to fold unless the box equals the step in both axes, within the module's
     tolerance.
   - E04 shares the samples by interval width.
   - E05 rounds the cap to a multiple of the lattice and reports the coarsening.
2. **B — work a page can drive** (E02, E03, E08). A measurement comes first, then a typed refusal
   or a reported coarsening against a stated budget:
   - a summed-area budget for a mesh;
   - a sweep for `clip_region`;
   - a key cap that takes the `past_the_keys` fallback.

   Fix E02 before the `backend.rs` comment, because that comment states E02's premise.
3. **C — the contract and the crate as a lesson** (E06, E07). One render-gpu test, then either a
   one-line `paints_nothing` guard or the closed finding. E07 lowers `MAX_EXTENT` to 2^23, or
   computes centres in f64, and corrects the comments.

No owner question was asked.
