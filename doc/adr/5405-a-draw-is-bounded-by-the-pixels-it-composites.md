# 5405 — A draw is bounded by the pixels it composites

Status: **accepted**. ISO 32000-2 §C.1 (informative: a processor's practical limits, and an
error past one); `CLAUDE.md` principles 3 (explicit time budgets against pathological content)
and 5 (a number the standard does not state is a documented choice); ADRs 0010 (`MASK_BUDGET`'s
headroom), 0650 (`Interrupt`), 5229 (the witness and what it left owed), 5365.

## Context

`GHOSTSCRIPT-695040-0.zip-99.pdf` states 25 610 strokes whose device width covers the sheet, so
each is composited over all of it. Profiled with the release `render_at` at 0.1 (317 × 245): 27%
`scan::mask_fill`, 19% `area::read_off`, 10% the accumulator's overlap check, most of the rest
`tiny-skia`'s pipeline stages — every one of them per pixel. No bound counts that: the
interpretation budgets count operators and bytes, `max_pixels` bounds the target once, and
`MAX_GROUP_BLIT_PIXELS` bounds groups, of which the page states none. ADR 5229 left the page owed
"a budget spent where the work is done, its constant from a census timed on both sides".

## Decision

- **The measure is composited pixels, counted as they are spent.** `render_cpu::composited`'s
  counter is charged by `encode_command` before each mark is drawn — the rows its clip admits by
  the columns of the surface, both narrowed to the marks' device reach grown by a pixel and the
  columns to the rectangle the clip admits — and by `draw_group` before each group's buffer is
  made, its band across the surface. One counter per draw, shared by every strip, nested soft mask
  and glimpse strip of it, so a page cut into more strips is not given more.
- **Past `COMPOSITED_LIMIT` the draw is refused** by `CpuRasterError::CompositedArea { spent,
  limit }`, before the charge that passed it is drawn. `CpuRasterizer::composited` reads the spend
  of the last draw, which is what the census reads; `safedocs survey` says the refusal on a line
  of its own (`refused:`) where it drops the rasteriser's other errors.
- **A spend and not a demand.** The group bound reads the list and refuses in milliseconds; this
  one is decided where each mark is drawn — the clip's band, the columns the chain admits, the
  strip — and a refused page returns its thread once the bound is spent. That is the cost, and
  `Interrupt` is still what gives a reader the thread back sooner.

## Measured

The census is `safedocs composited --dir <population> [--scale s]`, release build, each first
page drawn alone on a page-sized target, under `tools/bounded.sh --lock --long --tree 6` (four
threads, three other rounds working beside it). Its population: every `slow:` line of rounds 2628
and 2634's surveys (issue tracker, `openpreserve`; 27 pages) and of this round's
`batch6/poppler-gitlab` before pass (6), the witness and `poppler-57-0.pdf` — 35 pages.

| first page | composited pixels | drawn in |
|---|---|---|
| `GHOSTSCRIPT-695040-0.zip-99.pdf` at 0.1 | 1.99 G | 69 s |
| the same at 0.2 | 7.96 G (4.00 ×) | 363 s |
| the same at 1:1, by the area | ~199 G | refused |
| `GHOSTSCRIPT-688696-0.pdf` | 33.00 G | 308 s |
| `GHOSTSCRIPT-695040-0.zip-37.pdf` | 22.15 G | 124 s |
| `poppler-57-0.pdf` | 5.72 G | 135 s |
| `poppler-LINK-250-0.pdf` | 2.69 G | 59 s |
| `MOZILLA-1244729-0.pdf` | 2.23 G | 15 s |
| `poppler-469-0.zip-1.pdf` | 1.81 G | 1.9 s |
| `GHOSTSCRIPT-692799-0.pdf` | 1.42 G | 39 s |
| the other 27 | under 0.7 G | 0 to 191 s |

`COMPOSITED_LIMIT = 2^36` (68.7 G): the heaviest page that is not the witness with a factor of
2.08 over it, the witness 2.9 above it. **Refusal rate, with its conditions named**: one page of
the 35, the witness, at 1:1 on a page-sized target. Most of the slow pages spend under 0.5 G —
`MOZILLA-1025105-2` 5.5 M in 124 s, `GHOSTSCRIPT-692627-0` 0.38 G in 191 s, `poppler-478-0` 5.2 M
in 79 s: their time is another cost, and this bound neither holds nor hides it.

Tests: `composited::tests::a_mark_is_charged_the_area_it_is_composited_over` (fifty sheet-wide
round-capped strokes on a 100 × 100 page charge 50 × 10 000; ten 8 × 8 squares 10 × 100),
`a_draw_at_its_limit_finishes_and_one_pixel_under_it_is_refused` (the bound's two sides on one
list: `with_composited_limit(spent)` draws, `spent − 1` is refused with `spent` and the limit),
`a_draw_in_strips_spends_what_it_spends_whole` (one strip and four spend the same), and
`a_charge_up_to_the_limit_is_drawn_and_one_past_it_is_refused` (the counter alone).

## What this does not settle

- The charge is a bound: a group is charged its whole band across the surface, which is what its
  buffer is today; holding the buffer to the group's own columns (ADR 5365's left half,
  `poppler-57-0`) would lower both the work and the charge together.
- The bound is per draw, so a window or tile is bounded by itself, as `MAX_GROUP_BLIT_PIXELS` is.
- **The witness is refused only after about fifty minutes** at its own rate (7.96 G in 363 s). A
  demand read off the list before the draw — every mark's device bound by its clip's rows, as
  `pdf_render::group_cost` reads groups — would refuse it in milliseconds, and would have to be
  shown to be at least the spend for the same census to size it; that is the next step if a
  refusal's latency is wanted, and not built here.
