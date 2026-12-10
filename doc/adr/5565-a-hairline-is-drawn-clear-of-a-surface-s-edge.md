# 5565 — A hairline is drawn clear of a surface's edge, on the page's grid

Status: **accepted**. ISO 32000-2 §10.7.4 (a pixel is the half-open square of the device grid),
§8.4.3.2 and §10.7.5 (the thinnest line); `CLAUDE.md` principles 4 and 5; ADRs 2084 (a rectangle a
surface's edge cuts), 2132 and 2133 (a window is the page's grid), 3333 (the thinnest line under
unequal scales is the library's hairline), 5461 (which found this and left it owed).

## Context

ADR 5461 found that a one-row `rasterize_window` of `poppler-57-0.pdf` at 0.25 differs from the page
drawn whole, and bisected the main list to a white polygon fill. The fill was not the cause: the page
composites in a four-component blending space (`DisplayList::black`), and with the main list cut to
that fill the difference stayed while the black list's prefix bisected to command 64 273, a stroke of
length 0.207 under `/SA`, a round cap and a matrix stretching the axes unlike — §8.4.3.2's thinnest
line, which ADR 3333 hands to `tiny-skia`'s hairline. The page drew it 170 and 174 in rows 319 and
320; a one-row window of row 320 drew nothing, and a three-row window 171 and 160 in rows 320 and 321.

`tiny-skia` 0.12's anti-aliased hairline writes a pair of pixels across the line at each step, and
its blitters clamp the pair into the surface first — `fy = fy.max(0)` and the pair's first row
`lower_y.max(1) - 1` (`scan/hairline_aa.rs`, `HorishAntiHairBlitter`, and the vertical blitters for
columns) — so a pair whose first row is the one above the surface is written a row lower, at the
coverage of the clamped position. Its scalar clipper also chops a segment at the surface's edge,
moving the start the fixed-point walk steps from, which changed pixels of a long line far from the
cut. A strip's first row and a window's first row and column are a surface's.

## Decision

`scan::stroke` hands a stroke the library will draw as a hairline (its own `treat_as_hairline` test,
restated in `scan::hairline_edge`) to `hairline_edge::stroke`:

- **Where the hairline's reach crosses the surface's edge** — its vertices on the page's grid grown
  by four pixels, the cap's half pixel, the pair's second pixel and the library's own culling margin —
  it is drawn on a scratch surface holding the whole reach, whose corner is the reach's own on the
  page: the surface's pixels and mask copied in where the two meet, the library's stroke under no
  matrix, and the pixels inside the surface copied back. Every division of the page, and the page
  itself where its own edge is near, draws the same hairline at the same place in the same scratch.
- **Elsewhere on a surface that is not the page** the hairline is handed to the library as the page's
  vertices less the surface's corner (`surface::on_surface`), exact, rather than under the surface's
  matrix, which rounds at the surface's magnitude (ADR 0219). On the page it is the library's own call.
- The width handed over is the coverage the library's own test computes under the mark's matrix,
  which the same test returns unchanged under none; a width of zero stays zero.

Declined, to the library's own call: a dashed stroke (its dashes are cut in the path's space), and a
scratch past 8191 pixels a side or 2²² pixels, which the library would tile. The fixed-point walk is
the same for the page and every division because it is handed the same vertices less a whole number
of pixels, all positive: `fdot6::from_f32` truncates toward zero, and only positive values make
truncation commute with a whole-pixel shift.

## Measured

- `render-cpu/tests/all/first_row_of_a_surface.rs`: 72 hairlines (a dot, a short diagonal, a long
  shallow and a long steep line, in three caps) set at fractions about three rows and columns.
  **Failed first**: 108 windows of one to three rows or columns and 18 of 18 two-strip divisions
  differed from the page (a one-row window at row 28 held 255 where the page held 137). Both pass.
- `probe_r2670` (record 2670), whole against strips at 3 and 7 even cuts and three windows, base →
  this tree: `poppler-57-0` at 0.25 601 → 28 and 805 → 29 pixels, a one-row window 201 → 0, a
  window 82 → 22; `bug1721218_reduced`, `inks`, `GHOSTSCRIPT-695040-0.zip-19` at 0.25: 0 → 0.

## What this does not settle

- `poppler-57-0`'s remaining 28 pixels across strips come from another mark, not yet bisected.
- `evince-1013-0` at 1:1, 136 005 pixels wide, differs across strips by 7 203 pixels before and
  after: a page past the library's range takes other converters (ADRs 2058, 2166), a separate cause.
