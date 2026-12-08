# ADR 5205 — A wheel notch over a tagged page re-places again, from the page object it holds

Status: accepted, 2026-12-08. Session 2625, a measure round on `doc/todo/46`.
Context: ADRs 0775 and 0777 (the seam), 3285 (a page's first reading is made for its marks).

## Context

The brief asked how many wheel ticks over an unchanged view re-interpret, and what each costs.
`viewer-core/examples/wheel_cost` (new) drives a tier-2 host's wheel over ISO 32000-2
(`doc/ISO_32000-2_sponsored_EC3.pdf`) and counts a reading the only way a host can see one: a
render request whose `Arc<DisplayList>` is not the one the page was last drawn from. The list is
*held* by the instrument, because a list a host drops frees an allocation the next list can land
in, and comparing addresses then reads a new reading as the old one — the first attempt did.

**The premise did not hold.** A tick over an unchanged view — a scroll of nothing, a scroll
against the top, a zoom notch pressed against either bound of `Open::stepped` — read nothing and
asked for nothing on every page tried (1, 10, 407, 962, 1001): 0 of 64 ticks each, about 1 µs.
`set_magnification` already answers `Unchanged`, and a scroll moves no ink.

**What the same run found is that ADR 0777's seam had stopped working on this document.** Every
notch that does change the magnification read its `NoZoom` page whole: 64 readings in 64 notches,
`zoom_cost` 2.97–4.28 ms where ADR 0777 had left 96–529 µs. Two causes, attributed by profile:

1. ADR 3285 reads a page for its marks first and leaves §14.9's structure statements unread. A
   replacement made by such a reading carries a provisional readback, and `first_read` and
   `interpret_to_draw` therefore *dropped* it whenever the reading deferred anything — which on a
   tagged document is every page with a structure element. With no replacement, every notch
   interpreted the page.
2. With the replacement kept, three quarters of what was left (`perf`, page 962: `Open::page` 24%
   of 32% in `Viewer::handle`) was `open::read` walking §7.7.3's page tree for the page object the
   arrangement already holds — on a 1023-page document, `find_leaf` and its key comparisons.

## Decision

- **The replacement is kept with what its reading left unread** (`open::Replaceable`, its
  `deferred` flag). `replace` is used under the view the replacement was made under, which is its
  precondition: a reading for marks (`interpret_to_draw`) re-places from any replacement the page
  holds, and the re-placement says it is provisional exactly as the first reading did, so
  `OnScreen::readback` asks the structure when something reads it. A whole reading (`interpret`:
  a search, a print) re-places only from a replacement whose reading deferred nothing.
- **A re-placement takes `OnScreen::object`** instead of `Open::page`. A replacement outlives
  nothing `Open::stale` discards, and printing's change of purpose goes through `stale`, so the
  object beside a replacement was read under the same view.

Rejected: keeping the drop and settling the structure before making the replacement — it puts
§14.9's walk back on the first page's path, which ADR 3285 took off it.

## Measurement

Same sitting, the binaries before and after the change, ISO 32000-2, viewport 1100×1200.

| page | instructions per notch, before → after (`zoom_cost`, `perf stat`, 64-tick minus 0-tick) | `wheel_cost` notch median, min of 5, before → after |
|---|---|---|
| 1 (plain) | 1.44 M → 1.45 M | 2 µs → 2 µs |
| 10 | 13.3 M → 4.0 M | 2.75 ms → 265 µs |
| 407 | 9.7 M → 2.0 M | 1.30 ms → 124 µs |
| 962 | 19.8 M → 4.1 M | 2.73 ms → 337 µs |
| 1001 | 15.5 M → 3.2 M | 3.50 ms → 240 µs |

The machine was shared with three other rounds; the instruction counts are the figures to quote.

## Consequences

- `viewer::tests::a_notch_over_a_tagged_no_zoom_page_re_places_and_reads_back_the_structure`
  holds the replacement across a notch on a tagged page and the `/ActualText` readback on both
  paths; it fails with the old drop planted back. `a_wheel_tick_over_an_unchanged_view_interprets_nothing`
  holds the three unchanged-view ticks at the same list and revision with no render asked.
- What a notch now costs on a `NoZoom` page is `pdf_model::content::replace` itself — on page 10
  `draw_annotations` is about two fifths of it, restoring the checkpoint and completing the list the
  rest — which is ADR 0777's construction and `doc/todo/46`'s priced remainder.
