# 4805 — A dash past Table 18–1 in thicknesses is past the limits

Session 2575. Status: **accepted**. ADRs 4423, 4427; review 2572 finding 6.

## Context

Section 18.6.4 states `StrokeDashArray` and `StrokeDashOffset` in multiples of the stroke's
thickness, and the writer divides §8.4.3.6's user-space lengths by the width. Each length was asked
to be within Table 18–1's ±10¹² before the division and not after, so a representable dash under a
width near 10⁻⁹ was written as 3·10¹² thicknesses. Table 18–1 is what a consumer "SHOULD be able to
process" (\[S11.8]); past its own limits it "MUST instantiate an error condition" (\[M11.5]), which
loses the page.

Review 2572 also read Table 18–1 as bounding the dash-gap segments at 1 000. Read again, the
table's row "Number of dash-gap segments in `StrokeDashArray` property" says "No preset limit" —
"Practical number of dash-gap segments depends on the `StrokeThickness` and the total length of
the stroked path"; the 1 000 beside it is the row above's, "Number of fixed documents in a fixed
document sequence". That half of the finding was a misreading.

## Decision

A stroke any of whose dashes, gaps or phase divided by the width passes ±10¹² is
`Construct::PastTheLimits`, the row a coordinate past the limit already is, and its region is the
oracle's (`classify::dashes_representable`). The array's length is not asked.

## Consequences

Such a stroke prints as the oracle's raster instead of risking the page. Test:
`rendering_rules.rs` `a_dash_past_table_18_1_in_thicknesses_is_the_oracles_region` (failed first:
no fallback).
