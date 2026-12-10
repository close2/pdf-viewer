# 5944 — A shown code the producer's map leaves out is derived, or the font is refused by name

Session 2717. Status: **accepted**.
Context: ISO 19005-2 section 6.2.11.7.2; ISO 32000-1 §9.10.2; ADR 5855 (the validator row
`fonts/to-unicode-maps-every-shown-code`), ADR 1115 (the derivation), `doc/pdf-a-conversion-limits.md`
section 4.3.

## Context

ADR 5855 added a row for a `/ToUnicode` that exists but leaves out a code the page shows, for a font
no exemption covers. No table of `decision.rs` named it, so `decide` answered it with the catch-all
refusal and `archive_unconsidered.txt` carried it.

## Decision

The row is answered by `Rewrite::ToUnicode`, the derivation that already answers the presence and
the usable-values rows (`decision/fonts.rs`'s `REMEDIES`, and `UNICODE_REQUIREMENTS` in
`prepare/font_rewrites.rs` so its fonts are the ones derived). No new code is needed in the
derivation, because it already does the two things this row asks: every usable value the producer
stated is carried across unchanged, and a code the table never held is answered by §9.10.2's second
method — the selected glyph name through the Adobe Glyph List Specification's algorithm, so a
suffixed or `uni` name derives although neither list holds it. A font with one shown code that
derives nothing produces no `CMap`, and the row is refused with the sentence naming why
(`NAME_NOT_LISTED`, `NO_GLYPH_NAME`, or for a Type 0 font `NOT_A_SIMPLE_FONT`): a guess would be a
claim the file does not make. The row is struck from `archive_unconsidered.txt`.

## Consequences

- Tests: `a_shown_code_the_producers_cmap_leaves_out_is_derived_and_the_producers_value_kept` (a
  Type 1 font showing `A` and `A.sc` with a map of `A` only) and
  `a_shown_code_nothing_in_the_file_maps_refuses_the_row_by_name` (the same with `g471`); both
  failed before on the catch-all. The first's output passes ours and veraPDF 1.30.3 at 2u.
- A Type 3 font does not reach the row: the validator asks `LoadedFont`, which does not load one.
