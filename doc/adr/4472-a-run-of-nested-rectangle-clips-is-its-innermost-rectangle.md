# 4472 — A run of nested rectangle clips is its innermost rectangle

Session 2526. Status: **accepted**. ADR 4447; ADR 0280; ISO 32000-2 §8.5.4; ECMA-388 section 18.2.

## Context

ECMA-388 section 18.2 allows sixteen nested canvases, and the writer opened one a link of the
list's clip chain: a page box, a form's `/BBox` and an annotation's rectangle stacked under a few
groups reach it, and the command became a region.

## Measured first

Merging every run of axis-aligned rectangles into their intersection, written on the job's pixels,
lost 557 inked pixels of `ausgabe1-evince`'s page 14 by up to 102 levels. Where two rectangles only
cross, the intersection's corner pixel is covered by the product of the two edges' overlaps, and the
oracle, which composes a chain by the smallest coverage (ADR 0280), draws the larger of them. Both
are readings of §10.7.4's set of pixels; the bound of ADR 4448 is not widened to absorb it.

## Decision

1. A run of consecutive clips each one axis-aligned rectangle on the job's pixels
   (`pdf_render::device_rectangle`) is one canvas where one of them lies inside every other:
   that clip is written, as itself, and the others are not. A rectangle inside another covers no
   pixel more than the other does, so the oracle's smallest coverage is that rectangle's own, and
   §8.5.4's intersection is that rectangle exactly.
2. Rectangles that cross start a new canvas; a clip that is not one rectangle is its own canvas.

## Consequences

The samples are within one level as before, and `ausgabe1-evince` is 3 KB smaller. A chain of
twenty-four nested rectangles is one canvas; twenty-four crossing ones stay a region (the test).
