# ADR 5374 — The mitre of a stroke under one device pixel is drawn on every backend

Status: accepted, 2026-12-09. Session 2646, `doc/todo/11` item 6's last decline.
Context: ADR 0398 (§8.4.3.5's mitre past `tiny-skia`'s ratio), ADR 1102 (the processor's
substitution boundary is one level of the raster, not one pixel), ADR 5325 (a mitre inside a dash).

## Context

After ADR 5325, `doc/todo/11` item 6 listed one decline: "A stroke at or under one device pixel.
There the library draws a hairline, which has no joins at all". `render_cpu::draw_long_mitres`'s
doc comment said the same. A hairline has no joins, so a sub-pixel stroke with a sharp mitre would
lose the whole spike. §8.4.3.5 states its ratio against the line width and names no width below
which a join stops being a join. §10.7.4 says "no shape ever disappears" about marks of exactly
this size.

## What was measured

The code does not decline at one pixel. `draw_long_mitres` and `draw_stroked_outline` decline
under `pdf_render::unmeasurable_width`, which is one *level* (1/255) of a device pixel (ADR 1102).
Above that, a stroke is the stroker's outline, joins included. `mitre_limit.rs`'s witness join
(ratio 166.676, limit 333) was stroked at 0.3, 0.6 and 0.9 user units, at scales 1 and 1.5, on
all three backends. The wedge is the ink above the vertex:

| width × scale | processor | raster | Vello |
|---|---|---|---|
| 0.3 × 1 | −0.24% | −0.24% | +17.64% |
| 0.3 × 1.5 | −0.36% | −0.31% | −19.32% |
| 0.6 × 1 | +0.38% | +0.41% | −1.97% |
| 0.6 × 1.5 | +0.11% | +0.16% | +4.58% |
| 0.9 × 1 | +0.11% | +0.16% | +4.58% |

Each backend reaches the tip, at most 1.0 unit short (Vello at 0.6 × 1). Vello's spread is its
own coverage of a sliver that is a fraction of a pixel wide over its whole length. It is not a
lost join, because a lost join reads −100%.

## Decision

Nothing disappears, so the decline was stale prose, not a defect. The bullet in `doc/todo/11` is
struck through, and `draw_long_mitres`'s comment now states the boundary the code takes.
`every_backend_draws_the_mitre_of_a_stroke_under_one_device_pixel` holds the four sub-pixel cases
on every backend: ink within 25% of the closed form (the worst reading is 19.3%) and the reach
within 2 units of the tip. A stroker that turned a sub-pixel stroke into a hairline would fail it
by the whole wedge. The test passed on the tree it was written against, so it is a gate, not a
fix. §8.4.3.5's ledger row stays `implemented`, with the test added and one sentence on the
sub-pixel case. Under one level, the stroke is §10.7.4's substitute and its wedge is under the
quantum too, as before.
