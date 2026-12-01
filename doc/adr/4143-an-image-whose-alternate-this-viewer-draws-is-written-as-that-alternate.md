# 4143 — An image whose alternate this viewer draws is written as that alternate

**The refusal where screen and paper differ is superseded by ADR 4187** (the window's rendition, at the loss `printed-rendition`).

Session 2427, an archive round. Status: **implemented** (`pdf-transform`: `archive/shown_alternates.rs`,
`Prepared::shown_alternates`, `Rewriter::shown_alternate`, the `ImageAlternatesAndOpi` arm of
`answer_of`). Context: review 2390 Q04. Clauses: ISO 32000-2 §8.9.5.4 (Errata Collection 3 Issue #79);
ISO 19005-2 section 6.2.8.1, ISO 19005-4 section 6.2.7.1.

## Context

`graphics/no-image-alternates-or-opi` was `Answer::Mechanical`: `/Alternates` removed from every image.
This viewer draws an alternate in place of a base image stating no `/OC` in two cases — step d) the first
alternate whose own `/OC` is visible, step c) in print the `DefaultForPrinting` one — so removing the
entry alone drew the base where the source drew the alternate, and nothing said so.

## Decision

- The preparation asks §8.9.5.4's steps c) and d) of every image stating no `/OC`, as `pdf_model`'s
  interpreter takes them, twice: under the default configuration reapplied for `View` and for `Print`
  (an unanswerable visibility is drawn, as the interpreter draws it).
- Base drawn in both: the removal is `Mechanical`, as before.
- One alternate drawn in both: the elegant remedy. The base image's object is written as that alternate's
  object as this rewrite writes it, its `/OC` removed (step d: "that OC in the image dictionary shall not
  be examined", and at the base's object it would be). The row is `Decision::Stated` with
  `ALTERNATE_IN_ITS_PLACE`: what goes is the base and the other renditions, which only a reader switching
  groups would have brought back — the same cost the removal always had.
- Screen and paper draw different images: one object can carry one, so either loses the other; refused by
  name (`SCREEN_AND_PAPER_DIFFER`). A loss naming the rendition lost, chosen per profile (`as-shown` the
  screen's, `as-if-printed` the paper's), is the remaining work; the converter states no purpose today.

## Consequences

`tests/archive/shown_alternate.rs` renders the source and the archive. No corpus document carries
`/Alternates` (pdf-model's own comment), so the robustness reach is nil and the clause reach is steps c)
and d) whole.
