# 4966 — A dashed or curved mixed mitre is the oracle's outline, filled

Session 2595. Status: **accepted**. Builds ADR 4894 point 2's remainder; ADRs 1348, 3334, 3495,
4423, 4782, 4783. ECMA-388 sections 18.1.4, 18.6.7.3; ISO 32000-2 §8.4.3.4–§8.4.3.6, §8.5.3.2,
§10.7.2, §10.7.4.

## Context

ADR 4894 states a stroke whose limit keeps some mitres and bevels others as one filled outline, on
a path of lines with no dash. A curve and a dash stayed the region (`MitreLimit`): a curve the
oracle may cut into pieces where it bends more tightly than the half-width, and a dash decides which
joins exist. Both are decided by the oracle's own calls, so the question is what those calls are.

- **A dash** (§8.4.3.6). `render-cpu`'s `draw_stroked_outline` cuts the pattern with `tiny-skia`'s
  dasher at the stroke's resolution scale, after `pdf_render::opened_where_a_dash_ends_at_the_close`
  (§8.4.3.4's cap at the close), and strokes the dashes with the stroker's mitre join under the
  file's limit, which bevels a join past it (§8.4.3.5). `pdf_render::mitre_wedges` declines a
  dashed path, so no long-mitre construction runs. Past `pdf_render::dashing`'s bound the pattern is
  cut over the page's grid or drawn solid at its coverage (ADRs 3334, 3495); a dash of no length is
  §8.5.3.2's mark, drawn apart.
- **A curve.** Where `folding_stroke_outline` finds a curve that may bend more tightly than the
  half-width it returns the union of convex pieces, flattened to a twentieth of a device pixel, with
  §8.4.3.5's mitre or bevel at each vertex (ADR 1348), and the oracle fills that. Otherwise the
  stroker offsets the curve, and a mitre join is a bevel join plus `mitre_wedges`' triangle taken
  from the curve's tangent there, as for a line.

## Decision

1. **The outline the oracle fills is written as one filled `<Path>`**, built by the same calls at
   the same scale (`figures::mitred_outline`): the dashes' stroked outline, the folding pieces, or
   the bevelled outline with every kept mitre's triangle. `render-cpu` exports
   `folding_stroke_outline` for this, so the pieces are the oracle's and no second construction.
2. **The bound.** The geometry is the oracle's to the bit. What remains is the consumer's scan
   conversion and, where the outline holds the stroker's offset curves, its flattening of them:
   §10.7.2 leaves flatness to the device, and those curves are filled as every curved fill the
   package carries is, so this adds no bound of its own.
3. **Still the region**: a dash of no length, a pattern past `pdf_render::dashing`'s bound, a
   segment of no length (ADRs 4782, 4783), and a width at or under `unmeasurable_width` (§10.7.4).

## Consequences

`stated_constructions.rs` reads three new strokes back (each failed first as the region): a dashed
one whose kept mitre's corner is ink and whose dash gap is paper, a curved one whose refused mitre's
bisector is paper, and a folding loop. `figures.rs` tells the three routes apart by the outline's own
shape and refuses a pattern with a zero dash. CI prints `stated-constructions.pdf` already; no new
fixture.
