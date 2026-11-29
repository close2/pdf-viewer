# 2373 — The CPU rasteriser audited against clause 8 as the oracle

A read-only audit of main at `82fb721b5`. It built nothing and ran no gate. I worked in the
worktree `pdf-viewer-audit4`.

Every cross-backend comparison rests on `render-cpu`. So this audit asks one question of it: where
does the pixel the oracle writes differ from the pixel ISO 32000-2 §8.4.3, §8.5 and §10.7 define?
It also asks whether each place `tiny-skia`'s behaviour stands in for the clause is stated as a
choice. The evidence is the code, the clause in `doc/md/`, and `tiny-skia` 0.12.0's own source,
read where the oracle hands it a decision. Each finding names the failing test a fix round writes
first.

The findings are in `doc/reviews/2373-cpu-rasteriser-audit/findings.json`, ids `2373-P01` to
`2373-P05`: **5 findings, none high, 2 medium and 3 low.**

## The findings

| id | severity | one line |
|---|---|---|
| P01 | medium | A pattern with a zero-length dash is dispensed at a resolution scale of 1 in the path's own space. Its dots drift along every magnified curve, about 16 px at the 13th dot of a 100 px circle. The comment says the path is in device-sized units, and it is not. |
| P02 | medium | Two portions of one fill, wound against each other in the same pixels, cancel in the winding integral, and `overlaps` sees no sign of it. Both rules then read `\|a − b\|` where they declare `a + b`, and with `a = b` the mark disappears. |
| P03 | low | `tiny-skia`'s dasher adds dash lengths in `f32`. Its comment says double. `[0.1 0.1]` over 1000 units ends about 0.096 units early, so a dash stands in a gap. |
| P04 | low | A smoothed image more than 65 535 samples across or down is divided by 65 535 (`u16::try_from(..).unwrap_or(u16::MAX)`). Its tail is never shown and the rest is stretched. |
| P05 | low | The residue that ADRs 1341/1347, `area.rs` and `doc/todo/11` state, "bounded by the overlap's own area", is twice that under the even-odd rule. P02's cancellation lies outside it. |

**Wrong pixels on every lane today.** P01 and P02. P01 applies to every dotted line along a curve
drawn magnified: round or square caps with a zero in the pattern, a common construction. The
oracle's answer there differs from the clause and from both device backends, which dash with
`kurbo`. P02 needs one path whose portions are wound both ways and share pixels. `re` with a
negative height, polygon sets from CAD and GIS producers, and §9.3.6's accumulated text clip all
make such paths. Then the oracle under-paints, which is the direction §10.7.4's "at least as large"
forbids.

**Latent.** P03 needs a pattern of non-dyadic lengths dispensed ten thousand times on one subpath.
P04 needs an image past 2^16 samples on one side. Neither is in a test, and neither is reported.

## The brief's list, item by item

Held means the code does what the clause says, or states a deliberate choice beside it with an ADR.

- **Non-zero and even-odd on self-intersecting and degenerate paths.** Held for overlaps that show
  a whole winding of two, and for every degenerate subpath. `pdf_render::collapsed` and
  `degenerate` state §8.5.3.3.1's pixel and §8.5.3.2's dot rule for all three backends. The gaps
  are P02 and P05.
- **`h` with zero-length segments, and `m` sequences.** Held. `begin_subpath` applies Table 58's
  "no vestige" to consecutive `m`, and `drop_trailing_point` applies §8.5.3.3.1's trailing `m`.
  `degenerate.rs` tests control points as well as end points.
- **Caps on zero-length subpaths and dashes.** Held as geometry: circles, oriented squares, and the
  end-of-subpath dash (`dash_end.rs`, `closing.rs`). The measurement that places them along a curve
  is P01.
- **Miter limit at exactly the threshold.** Held. `tiny-skia` bevels only where
  `sin(φ/2) < 1/limit`, so equality keeps the miter, as §8.4.3.5's "when the limit is exceeded"
  reads. Past the stroker's ratio of 90.51 the mitre is filled in by `mitre_wedges`. A **dashed**
  long mitre is declined there. That is stated in `mitre.rs` and counted as having no witness by
  ADR 0523, so it is not filed again.
- **Dash arrays with zeros, negative or all-zero dashes, and phase past the period.** Held.
  `apply_dash` draws a pattern breaking §8.4.3.6's "nonnegative and not all zero" solid and says
  why. It applies "incremented by twice the sum … until it is positive" by one `rem_euclid`, which
  is checked here against Table 55's `[2 1 3] -2`. `tiny-skia` reduces a phase past the period.
  ADR 3334 owns patterns past the dash bound.
- **Line width 0 under a non-uniform CTM.** Held. `device_width` and `as_drawn` (one device pixel
  at the widest stretch, no mitre) are stroked in device space where the transform is anisotropic.
  2155-B01 and B03 were fixed before this audit.
- **Stroke adjustment (§10.7.5).** Implemented and gated on `/SA`. `grid_fit` covers axis-aligned
  segments under a similarity transform, and `is_thinnest_line` covers the half-pixel promotion.
  ADRs 2530, 2553 and 3729 state the construction. Held.
- **Clipping with W/W\* and nested clips.** Held. A chain is met by `min` (ADR 0355), and
  `cuts_nothing` drops a containing clip (ADR 1095). Both are stated choices under departure (1) of
  `doc/todo/_scan-conversion.md`.
- **Text render modes 4–7.** Held. `end_object.rs` applies §9.3.6's non-zero union at `ET` and "no
  clipping shall occur" for an empty accumulator. `show.rs` applies the Type 3 rules for modes 3, 7
  and 4–7.
- **The coverage rule.** Anti-aliasing is departure (1), stated in `doc/todo/_scan-conversion.md`.
  `area` measures coverage as an exact area (ADR 1082), and `level_of` rounds it to nearest.
  ADR 1374 lifts a mark that would round to nothing.
- **Very large coordinates.** Held as a stated choice. `scan.rs` withdraws the library's
  anti-aliasing past 8191 device pixels and `area` past 32 767 (ADRs 0269, 2058, 2166).
- **Where `tiny-skia` differs from the clause.** Stated wherever the tree knows. Examples are the
  high-precision pipeline (ADR 0418), the hairline (ADR 0697), the miter-limit default, caps on
  degenerate subpaths, the end-of-path dot, the close-merging dasher, and the 90.51 mitre. The two
  the tree has not stated are P01's measure and P03's accumulator.

**The brief's premise that held only in part.** The brief names "8.4.3.6 flatness". In ISO 32000-2,
§8.4.3.6 is the line dash pattern and flatness is §10.7.2. `area.rs` states that it does not need
§10.7.2's permission and sets its own tolerance of 1/256 pixel. That was read and not filed.

## What was read, and what was not

**Read:**

- `render-cpu`'s `lib.rs`, `convert.rs`, `stroke.rs` (the stroke pipeline, the long mitres, the
  zero-length dashes and the outline), `image.rs`, and the module documentation of `scan.rs`,
  `area.rs`, `mask_cache.rs`, `thin_segment.rs`, `sub_pixel_rule.rs` and `centres.rs`.
- In `area.rs`: `overlaps`, `read_off`, `suspected_beyond`, the suspect test and `level_of`.
- In `pdf-render`: `paint.rs`'s `Stroke` and `smoothed`, `mitre.rs`, `degenerate.rs`,
  `dash_end.rs`, the entry of `grid_fit.rs`, and the module documentation of `collapsed.rs`.
- In `pdf-model`: `content.rs`'s dash, cap, join and miter readers, `content/path.rs`'s `m`, `h`
  and trailing-`m` handling, and `text/end_object.rs` with the Type 3 branch of `text/show.rs`.
- In `tiny-skia-path` 0.12.0: `StrokeDash::new`, `adjust_dash_offset`, `dash_impl` and the contour
  measure's curvature test.
- ISO 32000-2 §8.4.3.2–§8.4.3.6, §8.5.3, §9.3.6 and §10.7.4–§10.7.5 in `doc/md/`.
- ADRs 1341 and 1347, `doc/todo/11`'s residue, and review 2338 and 2155's findings, for overlap.

**Not read:**

- Most of `area.rs`'s set walk and `area/union.rs`.
- `stroke/folding.rs` beyond its chord count.
- `shading.rs`, `blend.rs`, `groups.rs`, `soft_mask.rs`, `strips.rs` and `encode.rs`. Clause 11
  compositing at the pixel was taken only as far as the high-precision pipeline and
  `thin_segment`'s stated order of operations.
- The stroker's own join and cap arithmetic inside `tiny-skia`.

## Overlap with earlier reviews

2338 (GPU against the oracle) and 2155 (§8.4–§8.5) were checked. 2155-B01 to B04 and D01 are fixed
in this tree. None of 2338-V01 to V08 is about the oracle's own geometry. A keyword search of
`doc/reviews/` (the dasher, the resolution scale, cancellation, the `u16` divisor) found no earlier
finding on these subjects.

## Fix groups, in order

1. **`area-residue`: P02 and P05.** Mark a fill as suspect when its subpaths' signed areas in
   device space have both signs and their device bounds share a row. That is one shoelace sum per
   subpath during `trace`, and it is cheaper than ADR 1347's measured cost of walking every row.
   Then restate the residue truly, in `area.rs` and by a new ADR, without editing 1341 or 1347.
2. **`dash-measurement`: P01, then P03.** P01 is one argument: give `zero_length_dashes` the
   `compute_resolution_scale(at)` that `draw_stroked_outline` already uses, and correct its
   comment. P03 is the larger change. Dispense the pattern once in `pdf-render` in `f64` and hand
   every backend the dashed path, as trap 2 asks of every other dash decision, or keep
   `tiny-skia`'s dasher and state its drift as a choice with the simulation's numbers.
3. **`image-extent`: P04.** Convert with `u32` → `f32`, which is exact below 2^24, and cite
   `MAX_SAMPLES` as the reason.

No owner question was needed: each finding is a reading of the clause, or a defect against the
tree's own stated rule.
