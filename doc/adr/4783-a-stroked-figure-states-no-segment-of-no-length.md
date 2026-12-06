# 4783 — A stroked figure states no segment of no length

Session 2572. Status: **accepted**. ADRs 4423, 4782; review 2572 finding 3.

## Context

ECMA-388 section 18.6.7.3: "When drawing mitered line joins, the presence of one or more degenerate
line segments between the non-degenerate line segments to be joined results in a mitered line join
of only the two non-degenerate line segments with an implied StrokeMiterLimit attribute value of
1.0." A limit of 1 cuts a mitre at half the line's width from the corner, where §8.4.3.5 draws it to
its tip. A repeated point is such a segment, and so is the `Z` after a line back to the figure's
start: the rectangle `m l l l l h`, which producers write constantly, printed one corner cut. Section
11.2.2.1 asks the same of a producer outright: "Line segments and curve segments SHOULD NOT be
specified as zero-length" [S4.1].

## Decision

A stroked figure is written without its segments of no length — a line to the current point, a
curve whose control and end points are all the current point — and without a line back to its
start that a `Close` follows, which the `Z` draws (`xps::figures::without_zero_length`). Each
removal leaves the set §8.4.3.2 strokes unchanged, and the dash pattern's length along the figure
with it.

## Cost

A stroke so rewritten is written inline, not shared. Fills keep their zero-length segments: they
change no filled area, and [S4.1] for them stays in review 2572's list.
