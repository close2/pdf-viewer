# 5973 — A Type 3 font's shown code its map leaves out is derived from its Differences

Session 2721. Status: **accepted**.
Context: ISO 19005-2 section 6.2.11.7.2; ISO 32000-1 §9.10.2 and Table 112; ADR 5886 (a Type 3
font's shown codes are its bytes), ADR 5944 (the row answered by the derivation), ADR 1115 (the
derivation).

## Context

ADR 5944 recorded that a Type 3 font never reached `fonts/to-unicode-maps-every-shown-code`,
because the validator read shown codes through `LoadedFont`, which refuses a Type 3 font. ADR 5886
gave the validator `ShownCodes`, which reads a simple font's codes as its bytes (§9.4.3) whatever
its subtype. The question this round asked is whether the row now fires on a Type 3 font, and
whether the converter answers it or refuses it by name.

## Decision

It fires, and the converter needs no new code. `to_unicode::derive_one` already reaches a Type 3
font's glyph names through `Naming::Differences`, the font's own `/Differences` array, which
Table 112 makes "the complete character encoding" of a Type 3 font. A code the producer's map
leaves out is answered by §9.10.2's second method through the Adobe Glyph List Specification's
algorithm, the producer's usable values are kept, and a name the algorithm reads nothing from
refuses the row with `NAME_NOT_LISTED`, as ADR 5944 does for a Type 1 font.

## Consequences

- Tests in `pdf-archive-convert/tests/archive.rs`:
  `a_type_three_fonts_shown_code_its_cmap_leaves_out_is_derived_from_its_differences` (`/A` and
  `/A.sc`, a map of 0x41 alone) and `a_type_three_fonts_shown_code_nothing_maps_refuses_the_row_by_name`
  (`/g471`). Both assert the row fails on the source first; both pass on this base, so they pin an
  answer that ADRs 5886 and 1115 together already gave rather than a change.
- The first test's output conforms to ISO 19005-2 level U by this tree's validator and by
  veraPDF 1.30.3 (`PASS … 2u`).
- ADR 5944's last consequence line is superseded by this ADR.
