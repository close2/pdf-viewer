# 4144 — A JPEG 2000 image keeps the colour specification this viewer drew

Session 2427, an archive round. Status: **implemented** (`pdf-model`: `image::jpx_drawn_specification`,
`jpx_ranked_drawn`; `pdf-transform`: `archive/jpeg2000.rs`'s `selected`, `reduce`, `same_specification`).
Context: review 2390 Q05; ADRs 0973, 1383. Clauses: ISO 32000-2 §7.4.9; ISO 19005-2 section 6.2.8.3,
ISO 19005-4 section 6.2.7.3; ISO/IEC 15444-1 I.5.3.3.

## Context

The colour-specification remedy kept the one box with `APPROX` 1, or the first where every `APPROX` is
zero. This viewer draws by §7.4.9's order — precedence, then approximation, then the first it draws
(ADR 1383). A box of higher precedence beside the one marked best, or two unmarked boxes the second of
higher precedence, kept a box the window had not drawn, and `Loss::Jpeg2000ColourFallback`'s "a processor
that can use the kept specification sees no difference" was untrue there.

## Decision

- `pdf_model` exposes the ranking it draws with as `jpx_drawn_specification`, one function shared with
  `jpx_colour_choice`, so the two cannot drift.
- Where the image dictionary states no `/ColorSpace` and this viewer draws a box, that box is kept. The two
  standards' rules decide only where no box was drawn (a declared space, or none this viewer draws).
- **Two boxes marked best now convert** where this viewer draws one: the tie was broken in file order
  when the source was drawn, so keeping that box writes down a choice already made rather than making
  one. Where it draws neither, the refusal of `doc/pdf-a-mitigations.md`'s entry stands.
- The proof compared kept boxes with their positions in the data; a box kept from behind a removed one
  moves, so it now compares the fields the box states.
