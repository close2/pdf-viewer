# 2477 — The display list and its shared geometry audited whole

A read-only audit of main at `c0575b06e`. It built nothing and ran no gate. I worked in the
worktree `pdf-viewer-audit`.

`pdf-render` is the one description both lanes draw from: the display list, the program, and the
geometry that decides a mark once for every backend (dash ends, mitres, closing, degenerate
segments, thin segments, grid fitting, sub-pixel, edges, strips), with shading, soft masks,
separations, press conversion and transfer channels. This audit asks five questions of it:

1. Is each geometry rule cited to its clause, or stated as a choice where the standard is silent?
2. Is it drawn right from a valid file, in every user space?
3. Is every allocation a page can drive bounded?
4. Does the crate keep its one responsibility?
5. Is each optimisation explained with its figure?

The findings are in `doc/reviews/2477-display-list-and-shared-geometry-audit/findings.json`, ids
`2477-D01` onward. **7 findings: none high, 3 medium and 4 low.**

## The findings

**D01, medium. A mitre is lost where a zero-length segment reaches its vertex.**
- `mitre.rs`'s join walk takes the incoming direction from the previous segment's own two points.
- A repeated point (`100 0 l 100 0 l`) gives `Mitre::at` a vertex equal to its source, so the
  join is skipped.
- The CPU lane's caller bevels every join of the path and fills the wedges. That join is therefore
  bevelled where §8.4.3.5's limit admits the mitre.
- `outline.rs`'s hull walk has the same structure. The property test that holds the two walks
  together cannot see the miss, and the bound is short of the tip on the lanes that draw it.

**D02, medium. A short positive dash is drawn as a dot.**
- `split_dash_marks` calls any dashed piece no longer than `2 × ZERO_DASH` (0.002) a zero-length
  dash. It measures in the path's own space.
- The constant's argument assumes a user unit of 1/72 inch, and its safety rests on a corpus
  count. Neither holds under a magnifying form matrix or `cm`.
- Under `/Matrix [1000 0 0 1000 0 0]`, a 0.0015 dash, which is 1.5 points on the page, becomes a
  disc of the line's width on all three lanes.
- `dashes_showing_direction` declines any pattern with a gap of 0.002 or less, by the same space
  dependence.

**D03, medium. "Exactly" is decided in f32.**
- `dash_end.rs`'s end-of-rule dot and `closing.rs`'s dashed close compare `phase + length`,
  reduced by the period, for equality.
- The file's decimals rarely survive that: `[0 1.2]` on a 3.6-unit rule leaves a remainder of
  1.1999998, and the end dot is left to each dasher. That is the disagreement between lanes the
  module was written to remove.
- `closing.rs` also uses `f32::hypot` for the comparison. `dash_end.rs` explains that function's
  last bit is the platform's and refuses it for this purpose.
- 2373-P03 filed tiny-skia's f32 drift. This finding is pdf-render's own decision.

**D04, low.** `pattern_coverage` is called "exact" where a period is finer than a pixel. It
double-counts overlapping caps: 0.873 against the true 0.840 for `[0 0.9]`, round caps, width 1.

**D05, low.** Four inline quotations are not ISO 32000-2's words. Two are in `display_list.rs`'s
clip-bound comment (§8.5.4), one in `repeat.rs` (it cites §8.7.3.1, and the nearest words are
§8.7.1's, without its "shall be"), and "paint the pixel" in `sub_pixel.rs` and `edge.rs`.

**D06, low.** Some optimisations carry no figure:
- the parallel `split` floor in `press_conversion.rs`;
- `blending.rs`'s `resolve`, whose ADR 3701 holds no measurement;
- three strip-planner constants and the `replay_ratio` parallel loop;
- the `LET_GO_ON_THE_POOL` threshold;
- two `geom.rs` memos.

**D07, low.** Three comments carry a corpus count as prose, and two rest a decision on it.

## What held

- **One responsibility.** The manifest depends on `rayon` and `thiserror` alone. Nothing in the
  crate reads a document, and every conversion arrives sampled (`Color`'s argument), so a backend
  never sees a colour space.
- **§8.4.3.5.** The ratio `1/sin(φ/2)` and the clause's EXAMPLE are checked in the module. The tip
  sits at `(w/2)/sin(φ/2)`. A limit over the ratio is a bevel and not a clip. The zero-width and
  promoted-thinnest-line bevel (`Stroke::as_drawn`) follows §8.4.3.5's zero-width sentence and
  §10.7.5's NOTE.
- **§8.4.3.4 and §8.4.3.6's added sentences.** Closing reads *within* and *exactly* correctly on
  integer patterns. `DegenerateDashing.pdf`'s 490 and 488 perimeters are both decided as the
  clauses ask. Its only defect is D03's arithmetic.
- **§10.7.5.** Both requirements are read. The fit is within half a pixel at every width; the
  thinnest-line promotion is conditional on `/SA`, as the clause states it; and the
  non-similarity case is stated as a choice. 2248-B05's `FIT_BELOW` is gone (ADR 3729).
- **§8.4.3.2 and §8.4.1.** A negative width is clipped to zero, then stroked as one device pixel,
  at painting time only.
- **§10.5 and §11.7.5.2.** Transfer functions are chosen per pixel by the topmost elementary
  object, and applied to the screen's three components and the simulated press's four plus spots,
  in additive form. A spot colourant named by a Type 5 halftone gets its own table.
- **§10.8.3.** Separations run steps b) to d) as the clause lists them: the matte under each
  plane, Table 136's multiply unit, and an opaque result.
- **§11.5.3.** The device branch uses EXAMPLE 2's two formulas as written. The A23 departure for
  CIE-based groups is stated as the owner's choice.
- **§10.4.2.5.** No `DeviceCMYK` conversion is re-derived in this crate. It arrives sampled from
  the interpreter, so §10.4.2.5's route is the interpreter's to keep (2311-T02 filed the tests'
  copy of the table).
- **Budgets.** Every page-driven allocation found has one:
  - `MAX_DASHES`, with the region cut and the coverage fallback, reported as `LimitReached`;
  - `MOST_DASHES` and `MOST_CHORDS` in the collapsed stroke;
  - `MAX_PATCH_STEPS` and `MAX_PATCH_TRIANGLES`, under `pdf_colour::mesh::MAX_PATCHES`, so the
    two-triangle floor per patch cannot pass the triangle budget;
  - the ramp's `MAX_RESOLUTION`;
  - `MAX_EXTENT` and `TargetSpec`'s typed refusals for every raster-sized buffer;
  - the group blit bound, already filed by 2476-C01 to C03.

  The display list itself holds no command cap. Tiling copies are bounded where the document is
  read (`MAX_TILE_COPIES` and the list's byte budget, asked before each copy in
  `pdf-model/src/content/pattern/repeat.rs`). That placement is consistent with the crate reading
  no document.
- **Quotations.** 344 of the 387 checked are verbatim.

## What was read, and what was not

**Read by me:**
- `mitre.rs`, `dash_bound.rs` (to the region cut), `dash_end.rs`, `closing.rs` and `grid_fit.rs`,
  each in whole or in its load-bearing range;
- `degenerate.rs`'s zero-dash half, `transfer_channel.rs`'s map and resolution, and
  `separation.rs`'s and `press_conversion.rs`'s module arguments;
- `soft_mask.rs`'s luminosity shapes, `paint.rs`'s stroke width and thinnest line, and
  `display_list.rs`'s `Clip` and `Command` down to `Stroke`;
- the callers of the zero-dash helpers in three backends, and the interpreter's tiling budget.

**Read by three Sonnet censuses:**
- the 387 quotations against `doc/md/`;
- the page-driven allocations and their bounds;
- the optimisations and their figures.

**Not read:**
- `shading.rs` beyond its patch budget;
- `strips.rs`, `sub_pixel.rs`, `thin_segment.rs`, `collapsed.rs`, `repeat.rs`, `lattice.rs`,
  `medium.rs`, `reach.rs`, `selection.rs`, `video.rs`, `crop.rs`, `backend.rs` and `blending.rs`,
  except where a census quoted them;
- the rest of `display_list.rs` and `paint.rs`.

The brief's "whole" was not reached. About 4,000 of the crate's 30,181 lines were read by me.

## Overlap with earlier reviews

| finding here | earlier finding | relation |
|---|---|---|
| D03 | 2373-P03 | 2373-P03 is tiny-skia's dasher drift; D03 is pdf-render's equality decision. |
| D05 | 2311-D03 | 2311-D03's emphasised §8.7.4.5.4 quotation is excluded. |
| D06 | 2327-H11 | 2327-H11's parallel sites without a serial floor (reach.rs:147, 258, 396) are not re-filed. |
| none | 2476-C01 to C03 | `group_cost` was not re-audited. |

## Fix groups, in order

1. **A — the shared geometry's walks** (D01, D02, D03). Each has a failing pdf-render unit test
   written first.
   - D02 makes the zero-dash test a device-space one, or identifies zero dashes by pattern
     position instead of by length.
   - D03 decides coincidence on the file's own numbers rather than their f32 images, or states a
     derived tolerance as a choice. Either way `closing.rs` drops `hypot`.
   - D01 makes both walks skip a zero-length segment, keeping its predecessor's direction.
2. **B — the figures the optimisations owe** (D06): a measurement per site, or the site removed.
3. **C — the crate as a lesson** (D04, D05, D07): comment and quotation edits, and the quotation
   gate extended to inline quotations.

No owner question was asked.
