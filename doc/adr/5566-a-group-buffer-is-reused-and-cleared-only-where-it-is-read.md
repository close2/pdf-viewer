# 5566 — A group's buffer is reused, and cleared or copied only where it is read back

Status: **accepted**. ISO 32000-2 §11.4.4 and §11.4.5 (a group's result composited onto its
backdrop), §11.4.7 (an isolated group's transparent start); `CLAUDE.md` principles 2 and 4; ADRs 0328
(the backdrop copied over the band only), 5461 (a group composited back over its window).

## Context

ADR 5461 profiled `poppler-57-0.pdf` at 1:1 (`perf`, release `render_at`): `memset` was 12.4% of
the draw. Every transparency group allocated its buffer across the surface with `Pixmap::new`, which
zeroes it, and a non-isolated group then copied the band's rows of the page into it — for 978 groups
on that page, each the width of the sheet, when since ADR 5461 only the group's window is read back.

## Decision

- **A buffer a finished group hands back is the next group's.** `MaskCache` keeps up to two
  (`GROUP_BUFFERS_KEPT`: a group and the one it nests in draw into two at once), matched by size;
  a group nested deeper, or one in a band whose surface is another size, allocates as before.
- **Only what is read back is prepared** (`groups::initial_backdrop`): the group's window where it has
  one and its band across the surface where not — cleared for an isolated group and copied from the
  page for a non-isolated one. A fresh buffer is allocated zeroed, so an isolated group's needs nothing.
- **Why the rest may hold the last group's pixels.** Every operation a group's elements make on its
  buffer is per pixel — a mark composites each pixel from that pixel and its own coverage, a nested
  group's backdrop copy and composite are per pixel, `scan::intersect_group` and
  `CpuRasterizer::remove_the_backdrop` are per pixel — so no pixel inside the window is computed
  from one outside it, and `draw_group` composites back only the window (ADR 5461). Outside, a
  stale pixel produces a stale pixel nothing reads.

## Measured

- `a_group_drawn_into_a_reused_buffer_is_the_group_drawn_into_a_fresh_one` (98 groups, one in seven
  nesting another, every way a buffer comes back) on a page, a strip and a window, with and without
  ADR 5461's window: byte-equal to a fresh buffer per group, and at most two buffers allocated.
  **Failed first** with none kept: 106 buffers for 106 groups.
- `poppler-57-0` at 1:1, release `render_at`, main against this tree with ADR 5565's call planted
  away: CPU time (`perf stat` task-clock) **241.98 → 213.16 s, −11.9%**, against ADR 5461's 12.4%
  `memset`; user-space instructions 701.64 G → 700.40 G, so what went was the zeroing of fresh pages
  more than a user-space loop. Wall times at load 32-69, ABBA, base 102.6 and 101.2 s, this 115.4 and
  94.2 s: the machine's load is larger than the change, and they are not read as a speed-up. PNGs
  byte-identical to main at 1:1 and 0.25 and on `bug1721218_reduced`, `inks`, `evince-1013-0` and
  `GHOSTSCRIPT-695040-0.zip-19` at 0.25.
