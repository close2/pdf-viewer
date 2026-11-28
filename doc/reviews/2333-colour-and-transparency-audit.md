# 2333 — Colour and transparency audited against clauses 8.6, 8.7, 10.4, 10.5 and 11

A read-only round on main at `780363e65`; worked in the worktree `pdf-viewer-audit5`. Nothing was
built, run or fixed. The round compared the colour spaces, the shadings and the transparency model
with ISO 32000-2. It read `pdf-colour`, the CPU oracle's compositing (`render-cpu`'s `blend`,
`groups`, `soft_mask` and `shading`), `pdf-render`'s shared radial, soft-mask and luminosity
arithmetic, and the GPU raster path's `composite.wgsl` and `shading.wgsl`. The findings are in
[`2333-colour-and-transparency-audit/findings.json`](2333-colour-and-transparency-audit/findings.json),
in review 2326's form of review 2038's schema: **5 findings, none high, 2 medium, 3 low**. The one
wrong pixel the round found is K01. The other four are silent repairs.

Earlier work was checked so that nothing is filed twice. That covers review 2171 (clause 11) and
review 2184 (§8.6 and §8.7). It also covers the clause 8, 10 and 11 rows of review 2038, review
2194's silent-repair inventory, review 2248 (transfer functions on the window's route), and
reviews 2307 to 2327. Where a finding sits next to one of theirs, its evidence says how it differs.

## Method

The standard came first. The round read §11.3.5.2 and §11.3.5.3 with Tables 134 and 135, §11.5.3
and Table 142's `/BC` and `/TR`, §11.6.5.1's outside-the-box rule, §11.7.3, §11.7.4.5 with Table
146, §11.7.5.2, §11.7.5.3, §8.6.7, §10.5, §9.3.8, and §8.7.4.5.1 to §8.7.4.5.8, all from `doc/md/`.
The code was then read by range. Three narrow readings went to Sonnet subagents, one each for the
mesh shadings, the type 1 to 3 shadings, and the colour-space families. Each brief asked for the
code location, what the code does, and the spec sentence verbatim. Every point a finding rests on
was re-read in the code by this round, and the tiny-skia branch was read in its source.

## What holds

- **Every blend function, in both backends.** The GPU shader matches Tables 134 and 135 formula by
  formula. That includes PDF 2.0's continuous ColorDodge and ColorBurn (NOTES 11 and 13), HardLight
  switching on the source, Overlay as HardLight with its arguments exchanged, SoftLight's `D`, and
  `SetSat`'s `else` arm. The CPU computes the four non-separable modes itself (ADR 0047). The black
  component's rule for CMYK blending is the neutral degeneration of the RGB formulas (ADR 0277).
  ADR 3773's guarded `ClipColor` divisions are identical in both backends.
- **Group compositing.** The GPU's non-isolated Normal group is `mix(b, s, q·c)`. Multiplying
  §11.4.4's Result step through by αg gives exactly this. The non-Normal branch recovers the group
  as `e − (1 − αg)·b` and composites it under §11.3.6. The implicit knockout constructions of
  §9.3.8 and §11.7.4.4 composite with Normal and an alpha of 1.0, as both clauses state.
- **Soft masks.** §11.5.3's CMYK luminosity is `1 − min(1, 0.3C + 0.59M + 0.11Y + K)` exactly.
  A CIE-based group's luminosity is its `Y`. Outside the group's box, the mask is the transfer
  function applied to 0.0 (alpha) or to `/BC`'s luminosity (luminosity), and the GPU receives it
  as one uniform.
- **Overprint.** OPM 1 applies only to a current colour in DeviceCMYK. Images, shadings and
  stencil masks take Table 146's "other cases" row (ADR 2737). A group paints every component.
- **Shadings.** Several rules hold:
  - §8.7.4.5.4's "greatest value of s" is computed exactly wherever two roots exist.
  - Coincident axial endpoints and two zero radii paint nothing.
  - A reversed `/Domain` is not swapped.
  - Type 1 paints nothing outside its domain.
  - `sh` ignores `/Background`.
  - Type 4 edge flags and Tables 84 and 85's shared edges are taken from the right points and
    colours.
  - Type 7's sixteen points are in the printed order, and type 6's interior points use the
    standard formulas.
  - A parametric mesh interpolates `t` and applies the function afterwards.
- **Colour spaces.** Several rules hold:
  - An Indexed index is rounded and clamped.
  - Separation `/All` ignores its alternate, and `/None` never marks.
  - Lab clamps `L*` to 0..100 and `a*`, `b*` to `/Range`.
  - An unrecognised intent is RelativeColorimetric.
  - A colour operand count that fits no space is reported.

## Findings in brief

- **K01 (medium, wrong pixels, backends disagree).** A radial shading whose circles are identical
  is drawn by tiny-skia's degenerate convention on the CPU: a disc in the first colour and the
  outside in the last. The GPU, like the clause, paints nothing.
- **K02 (medium).** A malformed mesh stream (a bad edge flag, a part row, a part patch) ends the
  mesh with no report. §8.7.4.5.5 calls it an error.
- **K03, K04, K05 (low).** Indexed tables that are short, too large or nested, tint transforms of
  the wrong arity, and duplicate DeviceN names are all read without a word. So are CIE white
  points that are absent and ICC `/N` mismatches.

## Precision, stated

Group, mask and page rasters are eight-bit and premultiplied in both backends. A non-Normal
non-isolated group divides by an eight-bit group alpha to recover its colour. At αg = 1/255 the
recovered colour can be off by its whole range, but its weight in the result is αg, so the pixel
error stays within one level. An axial or radial function is sampled into a ramp at the
colouring's resolution, with a pair of stops at each `/Bounds` break, and is linearly interpolated
between samples. A mesh function goes through the same ramp. A soft-mask image is combined with
its image on the finer of the two grids, nearest-neighbour (`image/combine.rs`). None of these is
a finding: each is documented where it is made.

## Not read

The ICC engine's tag evaluation (`icc.rs`), §10.4.2's ordering of the CMYK-to-RGB routes, the
simulated press (§10.8.3) and the type 1 function lane's shader were not read; review 2308 and
review 2248 cover parts of them. `render-gpu` (Vello) was not read.

## Fix groups, in order

1. `shading-radial` — K01.
2. `mesh-errors` — K02.
3. `colour-space-validation` — K03, K04, K05, through the one repair channel (ADR 3477).
