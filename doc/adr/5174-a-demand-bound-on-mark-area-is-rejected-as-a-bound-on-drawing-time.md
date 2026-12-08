# 5174 — A demand bound on mark area is rejected as a bound on drawing time

Status: **rejected; nothing built**. ISO 32000-2 §C.1 (informative); `CLAUDE.md` principles 2 and 3;
ADRs 0343, 0650, 1082, and the group-blit bound beside which this one would have stood.

## Context

`GHOSTSCRIPT-695040-0.zip-99.pdf` (tika `batch2`) does not finish its first page on the processor:
more than fifteen minutes at 1:1, 25 s at a twentieth of that scale, more than 100 s at a tenth.
Its first content stream is damaged; the part ADR 0343's rule keeps leaves a `9413 w` in force
inside a `q` never closed, and 25 621 of its strokes — almost all two-point lines — each reach
across the 3168 × 2448 sheet. The content is the file's; what principle 3 owes is that the page
cannot hang.

The construction tried was the group-blit bound's one level down: add up, before drawing, the
device rectangle every fill, stroke and image covers inside its clip chain, and refuse a draw
whose sum passes a constant. Built and measured over the first pages of 33 468 documents (`pdf.js`,
tika `batch1` to `batch6`, `openpreserve`) at 1:1.

## What the measurement showed

- Measured at `Command::device_bounds`, a stroke reaches `width × miter_limit`, and
  `GHOSTSCRIPT-695040-0.zip-19` — the same family, 49 699 page-covering strokes — demands 385 G
  pixels and draws in half a second at a quarter scale. Measured at the stroke's real reach
  (`stroked_bounds`), it demands 27.8 M and the witness still 198.7 G: the overstatement was
  the mitre on lines that have no join.
- But the time a demanded pixel costs is not a property of the pixel. The witness draws at about
  20 M demanded pixels a second at a twentieth scale; `evince-1013-0` draws 39.6 G in 44 s, about
  0.9 G a second — forty-five times faster — and the witness's time grows faster than its area
  between a twentieth and a tenth. At a window's fit scale the witness demands about 18 G, less
  than a page that draws admits, so a constant that admits `evince-1013-0` at 1:1 admits the
  witness where the viewer actually draws it.
- `poppler-23773-1` and `poppler-490-0` demand 119 G and 96 G and do not finish at a quarter
  scale, where they demand a sixteenth of that: their slowness is not area either.

## Decision

No demand bound on mark area. It would refuse the witness at 1:1 and nowhere a reader sees it,
which is a bound on a number and not on the hang. The code is kept outside the tree as a patch
with the census (round 2621's scratch, `mark-bound.patch`).

## Consequences

- The witness stays a named open hang; the next round profiles where its time goes (the stroke's
  outline for a 9413-unit width, or the area pass of ADR 1082) before a bound is chosen.
- A bound that holds will be a **spent** budget checked where the work is done — pixels or
  segments a draw actually visits, refused by name — or a fix to whatever makes these strokes cost
  more than their area; either is argued in its own ADR.

## What would change this

A cost model measured to predict drawing time within a small factor across these pages and their
scales would make a demand bound sound again.
