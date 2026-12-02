# 2476 — The CPU rasterizer audited whole, as the oracle and as a lesson

A read-only audit of main at `c894a062d`. It built nothing and ran no gate. I worked in the
worktree `pdf-viewer-audit`.

`render-cpu` has two jobs (CLAUDE.md principle 2). It is the correctness oracle the cross-backend
comparison rests on, and it draws the frames the device refuses or is predicted to draw slower.
This audit asks three questions of it:

1. Does each drawing rule match its clause?
2. Is every allocation and every unit of work a page can drive bounded?
3. Would a student reading it learn the clause and the reason?

Review 2373 covered most of clause 8's geometry: fill rules, dashes, caps, joins, mitres, stroke
adjustment, clipping and images. This audit took the parts 2373 left unread: §11's groups, blending
and soft masks, the shadings, and the crate's budgets. Its findings were not filed again.

The findings are in `doc/reviews/2476-cpu-rasterizer-audit/findings.json`, ids `2476-C01` onward.
**7 findings, none high, 3 medium and 4 low.**

## The findings

| id | severity | one line |
|---|---|---|
| C01 | medium | A group's elements are rerun for §11.4.4's second set of variables, a knockout group's group alpha and a four-component black half, and nesting multiplies the reruns. `group_cost::walk` counts each group once, so a 16-deep chain is admitted at 2^15 times its counted work. |
| C02 | medium | A non-isolated knockout group's per-element whole-surface passes are uncounted by the blit bound. This is the budget side of 2327-H08. |
| C03 | medium | No budget sums the live surface-sized buffers. A 16-deep chain on the hosts' 2^28-pixel page holds about 32 GiB, and nothing refuses it. |
| C04 | low | `CpuRasterError::Allocation` promises a recovery that `Pixmap::new` cannot give: past the `usize` check, a failed allocation aborts, and render-cpu never checks the target's product. |
| C05 | low | `build_soft_mask` says §11.5.3 asks for a transparent backdrop. The clause asks for an opaque /BC backdrop, under any kind of group. |
| C06 | low | `blend.rs` says the blending colour space is the device's sRGB. Groups and pages composite in their own spaces, complemented CMY among them. |
| C07 | low | Three quotations of §8.5.3.3 and §10.7.4 are not the standard's words ("shall be closed implicitly", "paint the pixel"). |

**The budget findings come first.** C01 is the most serious. The group blit bound,
`MAX_GROUP_BLIT_PIXELS`, is the one guard against a page that asks for minutes inside
`draw_group`, and the CPU lane does not keep to it. The lane runs a group's elements twice
wherever §11.4.4's second set of variables is owed, and nested groups multiply those runs.
`walk` counts each group once. A 16-deep chain then admits 2^15 times the work it counted.
C02 is the same gap for a non-isolated knockout group, which costs several passes per element;
2327-H08 filed that loop's cost. C03 is memory. Nothing sums the surface-sized buffers alive at
once, and at the hosts' 2^28-pixel page a 16-deep chain holds about 32 GiB, which no bound
refuses. C04 is the error type that promises a recovery from that and cannot make one.

**What was checked and held.** Each item below was read against `doc/md/` and found right, or
found to be a choice stated beside the code with an ADR:

- **§11.4.4's non-isolated group under Normal.** `blend::interpolate` writes
  `(1 − w) × B + w × E(B)`. I re-derived it from §11.3.3 with source alpha `q × αg`. The removal
  cancels for every backdrop alpha, as the comment says.
- **§11.4.4's result step under any other mode.** `blend::remove_backdrop` applies
  `C = Cn + (Cn − C0) × (α0 ÷ αgn − α0)` on straight colour. It takes Table 140's group alpha
  from a second run onto transparency (NOTE 4).
- **§11.4.6 stage a) and b).** `blend::knockout_average`'s identity `f × E = S − (1 − f) × B`
  holds for every separable blend mode, because §11.3.6's premultiplied form is linear in the
  source alpha.
- **The isolated knockout group.** It is drawn as Source, with paths and cut clips taken through
  the two-stage pair. A soft-masked element's shape is stated apart from its opacity by pdf-model.
- **Table 135's four modes and §11.3.5.3's K rule.** Checked, with the clause's complement rule
  for subtractive spaces.
- **§11.3.6's compositing formula in `blend::composite`.** It has no division by `αr`, so NOTE 2's
  undefined case is unreachable.
- **§11.5.3's opaque backdrop for a non-isolated luminosity group.** Supplied by pdf-model's
  `state_mask_backdrop`. C05 is only about the comment that misstates it.
- **§8.7.4.5.3's `/Extend`.** Read as unpainted rather than padded, by `Sweep::at` and by the
  transparent end stops. §8.7.4.5.4's cone is drawn exactly by `fill_radial` where `is_a_cone`
  says the "greatest s" rule can change a pixel. Meshes and backgrounds are rastered once in
  pdf-render for both backends.
- **The sampled shading.** It is linearly filtered on both lanes over the device grid, and
  confined to its domain by ADR 0150's clip; 2475-R11 covers the stale comment on the device side.

**Where the two lanes differ, and whether it is said.**

- *Agreed by construction.* An opaque ramp is evaluated per pixel at the level the device writes
  (`nearest_level`, ADRs 2325 and 2340). Meshes, `/Background` and `/AntiAlias` shadings and
  exact radials are one `pdf-render` raster for both lanes.
- *Stated choices.* A translucent ramp keeps the gradient's `f32` arithmetic (ADR 2350).
  Anti-aliasing is departure (1) of `doc/todo/_scan-conversion.md`. Image reduction is ADR 0025.
- *A difference this audit found unstated:* none new. 2338-V02's group shape at the blit is
  still the open one.

**Parallelism and optimisations.** A Sonnet census found every parallel site in the crate and
every comment that names an optimisation. Each parallel site carries a figure or an ADR with one,
except those 2327-H11 and H12 filed. The "cheaper path" passages in `scan.rs` are correctness
arguments (the cheaper path is also the clause's), not optimisations owing a number.

**Quotations.** A Sonnet census checked 106 quotations of ISO 32000-2 in `src/` against `doc/md/`.
It found 27 blockquotes and 79 inline spans beside a § citation, and was calibrated on a quotation
with one word changed. 103 are verbatim and under the section they cite; three are C07, and I
re-checked those by hand. One bracketed alteration at `groups.rs:138` and one erratum's wording at
`stroke.rs:21`, held in `doc/errata/`, were counted verbatim.

## What was read, and what was not

**Read:**

- `blend.rs`, `groups.rs`, `compose.rs` and `image.rs` whole.
- `shading.rs` whole.
- `soft_mask.rs` to `mask_values`.
- `lib.rs`'s pipeline constant, the page path to the first allocation, and the error type.
- The knockout branch of `encode.rs`, and `mask_cache.rs`'s `admit`.
- `scan.rs`'s three "cheaper path" passages.
- In pdf-render: `group_cost.rs`'s module, `walk` and bound, `Command::Group`'s `isolated`, and
  `MeshRaster::build_within`.
- In pdf-model: `state_mask_backdrop`.
- ISO 32000-2 §11.3.4, §11.3.5.3, §11.4.6, §11.5.2 and §11.5.3 in `doc/md/`.
- Reviews 2373, 2475, and the findings of 2327, 2333, 2338, 2171 and 2248.

**By delegated census (Sonnet, the answers checked where a finding rests on them):**

- Every page-driven allocation.
- Every parallel and optimisation site.
- Every quotation of ISO 32000-2 in `src/`, against `doc/md/`.

**Not read:**

- `area.rs`, `area/union.rs` and `stroke/folding.rs` beyond the census. These are 2373's ground,
  and 2373 also left their set walk unread.
- `scan.rs`, `mask_cache.rs`, `strips.rs`, `glimpse.rs`, `surface.rs`, `reduced_images.rs` and
  `encode.rs` beyond the passages named above.
- `video.rs` beyond its parallel site.
- tiny-skia's own blend-mode arithmetic. The `separable_blend_oracle_audit` test pins it, and I
  did not re-derive it.

## Overlap with earlier reviews

2327-H08 is C02's cost side, and is cited rather than refiled. 2373-P01 to P05, 2475-R11,
2338-V02, 2333-K01 and K02, and 2171-B01 to B04 were checked against each finding here. None
repeats.

## Fix groups, in order

1. **A — budgets the CPU lane actually spends: C01, C02, C03, C04.**
   - Give `group_cost::walk` the CPU lane's run factors: ×2 into a non-isolated group with a
     non-Normal blend, ×2 into a four-component blending group, and per element for a
     non-isolated knockout group. Alternatively, have render-cpu charge a shared work counter as
     it draws, and refuse by name when the counter passes the bound.
   - Add a live-bytes ledger to `draw_group`, sized by a census, that refuses with a typed error
     before `Pixmap::new`.
   - Check the target's product in render-cpu itself.
2. **B — what a student reads: C05, C06, C07.** Comment-only.

No owner question was needed. Each finding is a reading of the clause or a defect against the
tree's own stated bound.
