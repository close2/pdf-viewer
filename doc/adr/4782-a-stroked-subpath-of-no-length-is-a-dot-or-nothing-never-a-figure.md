# 4782 — A stroked subpath of no length is a dot or nothing, never a figure

Session 2572. Status: **accepted**. ADRs 4423, 4428; review 2572 finding 2.

## Context

§8.5.3.2 paints a subpath of no length "only if round line caps have been specified, producing a
filled circle", and nothing under butt or projecting square caps; a lone `m` paints nothing.
ECMA-388 section 18.6.8 draws a closed one "a circular dot with a diameter of the stroke thickness"
whatever its caps, and an open one's start and end caps where they are not flat — a square cap as a
square — and leaves a figure of no drawing command implementation-defined (section 11.2.3). The
writer wrote such subpaths as figures, so `m h S` under the default butt cap printed a dot the
document never asked for, and the read-back, drawn by the oracle, could not show it [M11.1].

## Decision

A stroke's path goes through `pdf_render::split_degenerate`, the oracle's own split, before it is
written (`xps::figures::stroked`): the subpaths with length are the stroked `<Path>`, and under a
round cap the circles it returns are a second `<Path>` filled under the non-zero rule with the
stroking colour and opacity, written after the stroke as the oracle paints them. Under the other
caps nothing is written for them.

## Cost

The circles are stated at the document's width, not `pdf_render::point_mark`'s substitute for a
dot below the oracle's coverage quantum; a dot that small is below a device pixel at the job's
resolution and the printer's rule for it is section 18.1.4's own. Such a stroke is no shared
geometry.
