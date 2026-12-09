# ADR 5325 — A mitre inside a dash is drawn past the stroker's ratio, walked over the dashes

Status: accepted, 2026-12-09. Session 2640, `doc/todo/11` item 6's remainder.
Context: ADR 0398 (§8.4.3.5's mitre past `tiny-skia`'s ratio of 90.51, and its two declines),
ADRs 4894 and 4966 (`print-job`'s XPS outline for a stroke whose mitres are mixed).

## Context

ADR 0398 gave `render-cpu` §8.4.3.5's mitre where its stroker bevels every join sharper than a
ratio of 90.51, by filling `pdf_render::mitre_wedges`'s triangles into the bevelled outline. It
declined a dashed stroke: the walk was over the undashed path, so a wedge could land on a vertex a
gap had removed, and no document was known to need it. Both of `render-cpu`'s dashing routes
therefore left the join to the stroker, and the stroker bevels it. `print-job`'s dashed
mixed-mitre outline copied that construction, and with it the bevel.

§8.4.3.6 states what a dash does to a join: "The ends of each dash shall be treated with the
current line cap style, and corners within dashes shall be treated with the current line join
style", and its NOTE says a corner no dash contains is not painted. So the joins a dashed stroke
has are the dashes' own, and the decline has a construction that needs no new geometry.

## Decision

**Cut the pattern first, then walk the dashes with the pattern spent.** `draw_long_mitres` answers
an ordinary stroke with one comparison, as before (a limit at or under 90.51 cannot admit such a
join), then cuts the path with `tiny_skia::Path::dash` at the resolution `draw_stroked_outline`
cuts it with, asks `mitre_wedges` of the dashes under a dash-free copy of the stroke, and fills the
dashes' bevelled outline and the wedges as one path. A path whose dashes were already dispensed
(`marks.dashed`) is walked as it is. `mitre_wedges` keeps its own decline of a stroke that still
carries a pattern, since a caller that asks with one has not said which joins survive it.
`print-job`'s `dashed_outline` asks the same of the same dashes, at ratio 1 as its undashed branch
does.

## Consequences

- `render-raster/tests/mitre_limit.rs` draws the `LargeMitreLimit.pdf` join under `[60 10]` and
  `[50 10 0 10]` (the second reaches the zero-length-dash route), each keeping the vertex inside a
  dash, and under `[80 10]`, whose gap removes it. On the pristine tree, under `[60 10]`, the processor read 0.16 of
  the wedge's 4166.97 device pixels; now all three backends are within 0.1% of it, and none draws
  above the removed vertex. `print-job/tests/stated_constructions.rs` holds the XPS outline, whose
  read-back differed from the oracle's at the spike before.
- The cost on an ordinary stroke is unchanged: the comparison comes before any dashing.
- What stays declined is a stroke at or under one device pixel, whose hairline has no joins.
