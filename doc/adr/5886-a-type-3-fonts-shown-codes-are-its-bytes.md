# 5886 — A Type 3 font's shown codes are its string's bytes

Session 2710. Status: **accepted**.
Context: ISO 19005-2 sections 6.2.11.7.2 and 6.2.11.7.3; ISO 32000-2 §9.4.3 and §9.6.1; ADRs 5855
and 5858, whose rows this corrects.

## Context

Reading the converter against the validator (ADR 5887), two minimal sources whose only font is a
Type 3 font came back *conforms* from our judge and failed by veraPDF: one whose `/ToUnicode` states
code 65 and not the shown code 66 (6.2.11.7.2-1), one mapping a shown code to U+E000 with no
`/ActualText` (6.2.11.7.3-1). The sources failed ours in the same silence. Both rows read the shown
codes through `LoadedFont::decode`, and `LoadedFont::load` refuses a Type 3 font, whose glyphs are
content streams rather than a program; so both rows passed over every Type 3 font.

## The reading

Neither clause sets a Type 3 font apart. Its codes need no program: §9.4.3 states "With a simple
font, each byte of the string shall be treated as a separate character code", and §9.6.1 makes a
Type 3 font a simple font. **Ours was wrong; veraPDF's verdicts agree with the clauses.**

## Decision

`ShownCodes` in `table/fonts.rs` reads a Type 3 font's codes byte by byte and every other font's
through `LoadedFont`, and both rows ask it. A font of another kind that `pdf-font` cannot load is
still passed over, as before.

## Consequences

- Test: `a_type3_fonts_shown_codes_are_read_without_a_program`, failing before with the Type 3
  branch taken out.
- For lane 4: a 2u or 2a output carrying a Type 3 font whose map is silent about a shown code, or
  maps one into the Private Use Area with no `/ActualText`, now fails our second verdict where it
  passed; the remedies ADRs 5855 and 5858 name for the converter apply to Type 3 fonts too.
