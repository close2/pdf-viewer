# 5855 — A ToUnicode CMap maps every code the page shows

Session 2706. Status: **accepted**.
Context: ISO 19005-2 section 6.2.11.7.2; ISO 32000-1 9.10.3; veraPDF rule 6.2.11.7.2-1 (sixteen 2u
outputs, each read with veraPDF's own contexts and `qpdf`; the classes are below).

## Context

Of the sixteen outputs, fourteen carry a `/ToUnicode` that states nothing about a code the page
shows (Identity-ordered Type 0 fonts, symbolic TrueType fonts, Type 1 fonts with `/C`-numbered
names), one carries a predefined CMap's text with no `bf` mapping at all, and one (`029016`) is a
Type 3 font with no map and glyph names outside both lists.

## The reading

Section 6.2.11.7.2 asks for a map of the codes of at least every referenced glyph, unless one of four
exemptions holds. `fonts/to-unicode-present` asked whether the entry is there; nothing asked what
it maps. **Ours was wrong** for the fifteen.

## Decision

A new row, `fonts/to-unicode-maps-every-shown-code`, at part 2 from Level U: a font that states a map
and meets no exemption — the exemptions asked of the dictionary without its map, through
`to_unicode_owed`, and for a Type 1 or Type 3 font by the names of the shown glyphs — is reported for
each shown code the map states nothing about (`ToUnicode::states`, a `usecmap` base included).

## Consequences

- Test: `a_to_unicode_cmap_maps_every_code_the_page_shows`.
- `029016` is the presence row's, which rules the Type 3 exemption out only from a complete
  `shown` set; why it stays silent on this 1.1 MB stream is not established here and is left open.
- For lane 4: a 2u or 2a conversion meeting this row needs the missing mappings, which only the
  font's own content can supply (a code whose glyph name is in the Adobe Glyph List, or a program's
  own `cmap`); a code nothing in the file maps is a refusal under the row.
- **Read against the converter (ADR 5887).** A Type 3 font whose map states code 65 and not the
  shown 66 was written at 2u and passed ours while veraPDF failed 6.2.11.7.2-1: this row skipped
  every Type 3 font (ADR 5886). It is now **refused** by name (`fonts/to-unicode-maps-every-shown-code`,
  "this converter does not yet meet this requirement"). **Lane 4:** the missing mappings from the
  font's own names (a listed `/Differences` name gives its character); a code whose name is in
  neither list stays a refusal. `029016` at 2u is refused the same way since ADR 5885.
