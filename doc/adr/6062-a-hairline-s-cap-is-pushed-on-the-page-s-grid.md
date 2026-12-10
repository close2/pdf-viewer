# 6062 — A hairline's cap is pushed on the page's grid

Session 2732. Status: **accepted**.
Context: ISO 32000-2 §10.7.4 and §10.7.5; ADR 2132 (a window is the page's pixels), ADR 2133
(vertices on the page's grid, writes moved), ADR 5565 (a hairline clear of a surface's edge),
ADR 5983 and record 2722 (`poppler-57-0`'s window pixels).

## Context

Record 2722 left ten interior pixels where `poppler-57-0.pdf`'s first page at 0.25 parts from its
421 × 298 window from (210, 149). `window_probe` showed them in two groups. Nine part every window
from the page whose corner is right of about 300 — a 45 × 75 window from (530, 320) is
equal to a 120 × 130 one from (500, 290) and both part from the page and from a 600 × 150 window
from (0, 300). Bisected against that last window, 562 896 commands came to one: a stroke 0.103
units long, 1.2 wide, round cap, under `/SA`. §10.7.5 promotes it to the one-pixel line, and its
unequal matrix makes it the library's hairline in device space (ADR 3333), which
`scan/hairline_edge.rs` hands the library on the page's grid less a whole number of pixels.

`tiny-skia`'s hairline draws a round or square cap by pushing an open contour's end along its
tangent (`extend_pts`: π/8 for round, ½ for square), added in `f32` to the coordinates it was
handed. At 555.49 the sum is rounded to 2^-14, at 25.49 to 2^-19; for a stroke whose ink is a cap,
two pixels part by a level.

## Decision

`hairline_edge::stroke` makes the push itself, on the page's vertices, with the library's own
steps — the same tangent search, `Point::normalize`, constant and segment order — and hands the
library each segment as a contour of its own under a butt cap. Every surface is then the page's
pushed vertices less whole pixels. The page drawn whole whose hairline is clear of its edges still
takes the library's own call, which pushes at the page's coordinates: its pixels are unchanged.

## Consequences

- **Failed first**: `tests/all/a_short_stroke_in_a_window.rs`, four windows of the round cap, two
  pixels each; after, none. The square cap passed before and after: the same construction.
- A copy of the library's step is now ours to keep equal to it; a `tiny-skia` update that changes
  `extend_pts` is read against `capped_on_the_grid` (the test above is the instrument).
- The tenth pixel, (569, 375), parted the 421 × 298 and 331 × 247 windows from the page and from
  small windows, which agreed there. It was not bisected on its own: it went with this change, so it
  is the same construction at another capped hairline. After the change the
  421 × 298 window is the page's pixels, all of them (`window_probe`, 0 of 125 458 differ), and so is
  the 45 × 75 one against it.
