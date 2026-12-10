# 5701 — A stroke is fitted under `/SA` and a hairline dashed on the page's grid

Status: **accepted**. ISO 32000-2 §10.7.5 (automatic stroke adjustment), §10.7.4 (pixel boundaries
fall on integer device coordinates), §8.4.3.2 (the thinnest line), §8.4.3.6 (dash patterns);
`CLAUDE.md` principles 4 and 5; ADRs 0219 and 2132 (a surface's matrix rounds at the surface's
magnitude), 2530 and 3729 (the fit), 3333 (the thinnest line under unequal scales is the
library's hairline), 5565 (which left the remaining 28 pixels and the dashed hairline owed).

## Context

After ADR 5565, `poppler-57-0.pdf` drawn at 0.25 in three strips still differed from the page
drawn whole by 28 pixels, each by one level, none on a cut: they lay inside the middle strip,
rows 229 to 387. Two windows of the page (rows 198 and 100 down to 290, 24 columns) reproduced one
of them; the black list (`DisplayList::black`, record 2670's trap) cut to nothing still differed,
and the main list bisected to command 1 071, two nested groups of 1 507 hatching strokes
`0.072` wide under `/SA` and a matrix whose scales differ in the fifth decimal place. Removing the
groups, the clips and either half of the strokes in turn left one stroke that differed alone: a
line 0.24 units long along the device's x axis. Over 600 window tops its pixels took one of two
values, alternating with the top row, and the closed-form construction (`thin_segment::draw`) ran
for some tops and not for others.

`CpuRasterizer::draw_stroke` asked `pdf_render::grid_fit` under `to_device.of(transform)`, the
surface's matrix, whose translation holds the surface's corner. The fit maps the path to the
device, moves its vertices to pixel boundaries and maps them back; every one of those steps
rounds at the surface's magnitude (ADR 0219), so the fitted path differed by an `ulp` from one
surface to another, and a mark so moved could be admitted by `pdf_render::thin_segment` on one
surface and not on another, or measured at another area.

ADR 5565 left a dashed hairline to the library's own call: `tiny-skia` cuts the dashes in the
path's space and then draws each as a hairline with the blitters ADR 5565 keeps from a surface's
edge, so at a strip's first row the dashes were moved as the undashed hairline had been.

## Decision

- **The fit is asked under the page's own matrix**, `transform.then(to_device.page)`, the matrix
  `thin_segment` already admits marks under. §10.7.4 puts pixel boundaries on the device grid, and
  a surface's boundaries are the page's less a whole number of pixels, so the fit is the same
  fit; asked once on the page's grid, every division of the page strokes the same fitted path.
- **A dashed hairline is cut into its dashes before `hairline_edge` places it**: the path is
  dashed with the resolution scale the library would compute from the mark's matrix, which reads
  only the linear part and so is the same on every surface, and the dashes are then drawn as the
  undashed hairline is — on a scratch surface where their reach crosses the surface's edge, and
  as the page's vertices less the corner elsewhere. On the page clear of its edges the library's
  own call is made, and its own dashing is the same cut.

## Measured

- `render-cpu/tests/all/stroke_adjustment_on_a_surface.rs`: 97 strokes under `/SA` at
  `poppler-57-0`'s magnitudes, `poppler-57-0`'s own among them. **Failed first**: 471 windows of
  the page and 321 of 599 two-strip divisions differed. Both pass.
- `render-cpu/tests/all/first_row_of_a_surface.rs`'s marks under a dash pattern: **failed first**
  107 windows and 18 of 18 divisions. Both pass.
- Record 2687 has the witnesses, whole against strips and windows.
