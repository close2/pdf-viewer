# 4893 — The thinnest line is a pen one job pixel thick

Session 2586. Status: **accepted**. Builds ADR 4423 point 3; review 2584's stale row "zero-width
line". ADRs 3333, 4427, 4810; ECMA-388 sections 18.1.4, 18.6.12; ISO 32000-2 §8.4.3.2, §8.4.3.5.

## Context

ISO 32000-2 §8.4.3.2: "A line width of 0 shall denote the thinnest line that can be rendered at
device resolution: 1 device pixel wide." ECMA-388 has no such line. Section 18.1.4: "By definition,
a shape with an area width of 0 (that is, no included area) does not touch or cover any pixel
centers. A stroke with a width of 0 is treated in the same manner." So `StrokeThickness="0"` prints
nothing. Section 18.6.12's consistent-nominal-width convention (a dash array of `1 0` and an offset
below minus its sum) asks a consumer that knows it to draw a width of 0 "with a 1-pixel thickness"
[S11.31], and its own note warns that a consumer that does not "may [render it] with different
density or even not rendered at all". The writer sent every such stroke to the oracle's region
(`ThinnestLine`), which prints it but loses its sharpness at any resolution above the job's.

## Decision

1. **A pen of the width the oracle strokes**: `Stroke::device_width` — one job pixel in the path's
   space — with `Stroke::as_drawn`'s join, a mitre being a bevel because §8.4.3.5 says "When the
   line width is zero, the miter length is zero". The read-back is a positive width the oracle
   strokes as it stated, so check 3 compares the same geometry.
2. **Under a transform that stretches one direction more than another** no path-space width is a
   pixel both ways; the oracle strokes the path's device image instead (`device_hairline`, ADR
   3333), and so does the writer: the mapped path under the transform that places it, a pen one unit
   thick.
3. **Not the convention**: the thickness is stated, so no consumer can drop the line, and it is a
   job pixel rather than the consumer's own because the job's pixel is the device the oracle drew.
4. **Left to the region**: a dashed line under an unequal stretch (the oracle cuts the dashes in the
   path's space before the map, which a pen on the device image does not repeat), and a transform
   with no stretch to measure a pixel by. §10.7.5's adjusted stroke stays `StrokeAdjustment`.

## Consequences

`classify::pen` is the one statement of the pen; the classification and the writer both ask it.
`stated_constructions.rs` reads the markup's thickness and measures one pixel of ink in every
column and row the lines cross, under a similarity and under `4 0 0 1`. CI prints
`stated-constructions.pdf`.
