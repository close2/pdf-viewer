# 5887 — The converter read against the validator's new rows

Session 2710. Status: **accepted**.
Context: ADRs 5853–5858's consequences for the converter; ADR 5821's cross-check.

## Context

Round 2706 added or corrected six rows and wrote, beside each, what it expected the converter to
need. Those were predictions. This round converted one minimal source per prediction and judged each
output twice, with `pdf_archive::check` and veraPDF 1.30.3. Each source is a one-page file with one Type 3
font, so that the row under test is the only thing a conversion has to decide; the two that found
ours wrong are this tree's test fixtures now (ADR 5886).

## What the converter does today

| ADR | source | target | converter | ours | veraPDF |
|---|---|---|---|---|---|
| 5853 | container spelled `ext:schemas` | 2b | written | conforms | passes |
| 5853 | container an `rdf:Seq` | 2b | refused; with `metadata-property`, the container discarded | conforms | passes |
| 5854 | namespace described with `Foo`, packet states `Bar` | 2b | written, with a **second** description | conforms | fails 6.6.2.3.1-1, -2 |
| 5855 | Type 3 map silent about a shown code | 2u | written, then **refused** after ADR 5886 | conforms, then fails | fails 6.2.11.7.2-1 |
| 5856 | Type 3 `/Widths` disagree with `d0` | 2b, 4 | refused; with `type3-width-as-drawn`, restated | conforms | passes |
| 5857 | element `/Title`, `/Strong` | 2a | refused (no role map is guessed) | — | — |
| 5858 | Type 3 code mapped to U+E000 | 2a | written, then **refused** after ADR 5886 | conforms, then fails | fails 6.2.11.7.3-1 |

Each ADR's consequence list carries its line. Two of the seven rows were ours to fix, not the
converter's (ADR 5886). One is a reading: 5854's second description, which ours accepts and veraPDF
does not, because nothing this tree has read of section 6.6.2.3 says a namespace is described once.

## For lane 4, as brief lines

1. Restate an `rdf:Seq` or `rdf:Alt` extension container as an `rdf:Bag` of the same items instead of
   discarding it under `metadata-property` (5853).
2. Merge an undescribed property into the existing description of its namespace rather than writing a
   second description (5854).
3. Write a Type 3 or Type 1 font's missing `/ToUnicode` entries from its own listed glyph names, and
   refuse only a code whose name is in neither list (5855, 5885, 5886).

## Consequences

- No converter code changed here; the converter's `archive` module is lane 4's.
- The cross-check after this round's validator changes: 282 conversions, 134 written (138 before),
  13 veraPDF-only rules (15 before); 6.2.11.7.2-1 and 6.6.2.3.3-1 are gone, and `029016` at 2u is refused.
