# 5462 — A draw the list already puts past the bound is refused before it draws

Status: **accepted**. ISO 32000-2 §C.1 (informative: a processor's practical limits); `CLAUDE.md`
principles 2 (nothing on the launch path that need not be), 3 (time budgets against pathological
content) and 5 (a number the standard does not state is a documented choice); ADRs 5405 (the bound,
and this as its named next step), 5461.

## Context

ADR 5405 bounds one draw by the pixels it composites, counted as they are spent, and named its cost:
`GHOSTSCRIPT-695040-0.zip-99.pdf` at 1:1 is refused only once the bound is spent, near fifty minutes
in. A demand read off the list would refuse it at once, and **must never refuse a page the spend lets
finish** — so it has to be a number the spend cannot come in under, not an estimate of it.

## Decision

- **`composited::least_spend`, a lower bound.** Each mark counts the whole pixels inside its reach
  (`encode::marks_reach`, as the charge reads it, and `Command::device_bounds`, as a strip culls it),
  inside the rectangle its clip chain admits wholly (`DisplayList::clip_admits`), inside the part
  drawn; a group's elements inside the group clip's rectangle. Each such pixel is in the clip's band
  and admitted columns, and in every strip that draws it, so each is charged. Whatever cannot be
  bounded that way counts nothing: a mark under a soft mask, a clip with no wholly admitted rectangle
  or a page off the axes, shaped elements, knockout groups and groups in a colour space of their own,
  group buffers, soft masks' lists.
- **`CpuRasterError::CompositedDemand { demanded, limit }`**, raised by `draw_shown` beside the group
  bound before the pixmap, against the same `COMPOSITED_LIMIT`; `safedocs survey` says it on its
  `refused:` line. `CpuRasterizer::least_composited` reads it for a census.
- **The launch path pays a count, not the walk.** `composited::may_pass` counts the leaves; a list
  whose leaves times the area drawn is within the limit cannot be refused, and is not walked. The
  walk is 0.42 s on `poppler-57-0`'s 562 896 commands and 45 ms on the witness's.

## Measured

- The witness at 1:1: refused by the demand, 198.7 G against 68.7 G, the whole `render_at` run
  (open, interpret, refuse) **327 ms**, where the spend took ~50 minutes.
- Every census page of ADR 5405 (36) and `poppler-57-0`: no demand above its spend at 1:1.
  `GHOSTSCRIPT-695533-0` 156.48 M against 156.97 M spent; `zip-37` 22.143 G against 22.147 G;
  `GHOSTSCRIPT-688696-0`, the heaviest that finishes, 0.47 M against 33.0 G — not refused.
- Tests: `a_draw_its_list_puts_past_the_limit_is_refused_before_it_draws` (thirty sheet-wide strokes,
  limit one short: refused by the demand having spent 0), `the_least_a_list_foresees_is_never_more_than_the_draw_spends`
  (unclipped, cut, held and grouped marks; one strip and four), and in `pdf-model`'s
  `composited_demand` the witness refused before it draws and `GHOSTSCRIPT-688696-0` not refused.

## What this does not settle

`GHOSTSCRIPT-695040-0.zip-19.pdf` draws in 0.4 s at 0.25 and was drawn in 0.49 s at 1:1 before ADR
5405, which now refuses it there at 68.7 G spent after 0.3 s: its demand alone is 385 G. The spend's
rectangles overstate this page's work by orders of magnitude, so the measure, not this demand, is
what refuses a page that would finish. Owed to ADR 5405's census.
