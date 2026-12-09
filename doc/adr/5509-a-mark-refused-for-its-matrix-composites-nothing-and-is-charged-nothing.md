# 5509 — A mark refused for its matrix composites nothing, and is charged nothing

Status: **accepted**. ISO 32000-2 §8.3.4 NOTE 3 (a matrix with no inverse carries a mark onto a line
or a point) and §C.1 (informative: practical limits); `CLAUDE.md` principles 1 (no silent fallback),
3 (time budgets) and 5; ADRs 0482 (the refusal, for images), 5405 (the spend), 5462 (the demand).

## Context

Since ADR 5405, `GHOSTSCRIPT-695040-0.zip-19.pdf` at 1:1 is refused: it drew in 0.49 s before, and
the spend passed `COMPOSITED_LIMIT` (68.7 G) in 0.3 s; with ADR 5462 its demand alone read 385.43 G.
Read off the list (52 628 commands at 3168 × 2448): **49 696 marks have device bounds that are not
finite** — their matrices are, as this damaged stream leaves them (`a: NaN, c: inf, e: inf`) — and
those alone account for 385.41 G of the demand, one sheet each. Every one of them draws nothing:
`draw_fill`, `draw_stroke` and the image draw each ask `pdf_render::paint_space` first and refuse a
mark whose matrix has no inverse (§8.3.4 NOTE 3; a matrix that is not finite has none). But the
charge (`encode::composited_over`) and the demand (`composited::Least::mark`) read the marks' reach,
which is `NaN`, through `f64::max` and `min` — which return the other operand — and so measured the
whole band and the whole sheet for marks that composite nothing.

## Decision

- **`encode::refuses_mark`** states the refusal once for the measure: a fill, stroke or image whose
  matrix `paint_space` cannot invert. `encode_command` returns before the clip, the charge or a
  computed blend mode's layer for such a mark, so it is drawn as nothing exactly as before, and
  charged nothing; `Least::mark` counts it nothing. The draw routes keep their own refusal, which
  is the one `pdf_render` states for all three backends (trap 2).
- **The demand stays a lower bound of the spend**: both now count a refused mark as zero.

## Measured

`render_at`, release, A/B in one sitting at load 120–145 (four lanes' builds beside it); base is
round 2657's tree with the limit raised to 2^42 so that it draws what it would refuse:

| page | scale | base | this | PNG |
|---|---|---|---|---|
| `GHOSTSCRIPT-695040-0.zip-19` | 1 | 0.55 / 0.77 s (refused at the real limit) | 0.58 / 0.59 s, drawn | identical |
| the same | 0.25 | 0.39 / 0.49 s | 0.39 / 0.45 s | identical |
| `GHOSTSCRIPT-695533-0` | 1 | 1.75 s | 1.53 s | identical |
| `GHOSTSCRIPT-688696-0` | 1 | 3.39 s | 2.53 s | identical |
| `GHOSTSCRIPT-695040-0.zip-99`, the witness | 1 | — | refused by the demand in 0.34 s | — |

`zip-19`'s demand at 1:1 is now 19.67 M. The witness is unchanged: its spend at 0.1 is 1.99 G as in
ADR 5405 (66 s), so none of its marks is refused, and the refusal does not depend on the scale; the
68.72 G its refusal names is where `least_spend`'s walk stops past the limit, not its whole demand.

ADR 5405's census again (`safedocs composited --scale 1`, its 34 pages, `tools/bounded.sh --lock --long
--tree 6`, load 100–130): nothing refused; the heaviest is `GHOSTSCRIPT-695040-0.zip-37` at 22.15 G
(142 s), unchanged, and `GHOSTSCRIPT-688696-0` now spends 13.12 G (223 s) where it spent 33.00 G —
this round's base carries ADR 5461's group windows as well, so the drop is not this change's alone.
`COMPOSITED_LIMIT` keeps 2^36: the heaviest page that finishes is now 3.1 under it and the witness 2.9
above it, and its comment and `composited_demand`'s heaviest page say so.

Tests: `composited::tests::a_mark_refused_for_its_matrix_is_charged_nothing` (a thousand strokes and
a thousand computed-blend fills under `zip-19`'s matrix beside one 8 × 8 square: demand 64, spend 100
under a limit of 100, pixels the square's alone; failed first with a demand of 20 000 064), and
`composited_demand::a_page_of_marks_refused_for_their_matrix_is_drawn` on the page itself.

## What this does not settle

- A mark whose matrix is finite but whose device reach overflows to infinity is not refused by
  `paint_space`, and its charge is still the band: no census page states one; `zip-19`'s twelve
  marks past 32 767 device pixels are finite and charged their reach.
- ADR 5229's box: a finite mark's charge is still its reach's rectangle, where `scan::banded` draws
  bands held to the columns its path reaches. No census page needs it measured more finely.
