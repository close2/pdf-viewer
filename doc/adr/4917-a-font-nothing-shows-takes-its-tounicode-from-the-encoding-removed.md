# 4917 — A font nothing shows takes its ToUnicode from the encoding removed

Session 2589. Status: **accepted**, built in `pdf-transform` (`archive/to_unicode.rs`'s
`from_stated_encoding`, `archive/sites.rs`'s `symbolic_truetype_encodings`, `Sites::to_unicode`).
Context: ADRs 4854, 4855; ISO 19005-2 sections 6.2.11.6 and 6.2.11.7.2; ISO 32000-2 §9.10.2,
§9.10.3, §12.7.4.3; record 2581's left item 2.

## Context

ADR 4854 removed `/Encoding` from a symbolic TrueType font no operator shows (a form's `/DR`
`SegoeUI`, `/WinAnsiEncoding`, no program), and kept the refusal at levels A and U, because the
predefined encoding is what exempts the font from section 6.2.11.7.2's `/ToUnicode`: 9 of the
walk's 2a refusals and the same inputs at 2u.

## The clause, read by its words

Section 6.2.11.7.2 asks every font outside its exemptions for a `/ToUnicode` CMap mapping the
codes of at least every glyph the file references (paraphrased; ISO 19005 is cited, never quoted).
A font no operator shows references no glyph, so any well-formed map meets the sentence. The
question is only which map is honest.

## Decision

1. **The map is the one the removed encoding states.** Each code the encoding names (Annex D's
   table for `WinAnsiEncoding`, `MacRomanEncoding` or `MacExpertEncoding`, overlaid by a
   `/Differences` array where the encoding is a dictionary) is mapped through its glyph name by
   §9.10.2's second method, the reading `to_unicode::derive` already makes for shown codes. The
   meaning the producer stated moves from the entry section 6.2.11.6 forbids into the entry
   section 6.2.11.7.2 asks for; nothing new is asserted, and no referenced code can contradict it.
2. **Only for a font no operator shows, and only where the rule binds** (the report judges
   `fonts/to-unicode-present` and the font states no map). A shown font is still answered by the
   glyph comparison of ADR 4854 alone, and the output check catches a removal that forfeits.
3. A name the Adobe Glyph List does not resolve is left out rather than refusing the font, unlike
   `derive`'s rule: that rule protects a referenced code, and none is referenced here.

## Rejected

- **An empty map** (a codespace and no `bfchar`): it meets the words too, but states less than
  the file did; the encoding's names are the producer's own statement.
- **Removing the font from `/DR`** where no field's `/DA` names it (§12.7.4.3): it answers only
  that case, and the corpus's fonts are the fields' named face.

## Fixtures

`tests/archive/truetype_cmap.rs`'s
`a_symbolic_truetype_font_no_operator_shows_loses_its_encoding_without_a_program`, failing first
with the source reverted (refused at 2u); its 2b and 2u outputs pass veraPDF.
