# 6102 — Language identifiers and image interpolation, read to their clauses

Session 2737. Status: **accepted**; nothing built. Context: ISO 19005-2 sections 6.7.4 and
6.2.8.1, ISO 19005-4 section 6.2.7.1; ISO 32000-1:2008 14.9.2; RFC 3066 section 2.1; ISO 32000-2
§8.9.5.3 and §7.9.2; `doc/questions/A48`; ADRs 2066, 2067, 3373; round record 2728's ranking.

## Context

The round was asked whether the language-identifier classes (`element-and-property-list` 26 at
2a, `catalog` 15) and `graphics/image-interpolation-is-off` (20) have an answer that loses nothing
and invents nothing, or whether the loss stands, and by which clause.

## Language identifiers

The parts send a `/Lang` to ISO 32000-1's 14.9.2: the empty text string, or an RFC 3066
`Language-Tag`. That grammar admits letters of either case, so a tag that differs from a valid
one only in letter case already meets the row and is never among the failures. Its one separator
is the hyphen. So a spelling of a valid identifier that fails the row would have to differ by
something the grammar defines as the same, and the census of all 41 sources found none:

- **Six real files** (five Cabinet of Horrors, one pdfbox) state `EN-GB` or `DE` followed by a
  NUL byte. No clause makes a trailing NUL part of a text string's end. ADR 2066 already read this
  case: removing the byte guesses what the producer meant.
- **The fixtures** state `15-HR`, `12-BE`, `-BG`, `-pt`, `1-pt` (no primary subtag of letters),
  `portugues-pt` (nine letters), `nl-1234abcde` (a nine-character subtag), `az/Latn` and `de/AT` (a
  slash, which the grammar does not use as a separator), and Cyrillic or private-use characters.
  None names a language by the grammar. A slash read as a hyphen is the converter choosing a
  meaning, which A48's line ("never fill in an absence") forbids.

The loss stands for every source: the empty identifier, §14.9.2.2's statement that the language is
unknown, as ADR 2066 built.

## Image interpolation

§8.9.5.3 calls interpolation "an attempt to produce a smooth transition between adjacent sample
values" and the entry "only a hint" a processor may ignore. Writing it false withdraws the
producer's hint from every reader that would act on it, which is the loss ADR 3373 names. Only
one case is loss-free by that sentence: an image whose samples are all equal has no transition
between adjacent samples to smooth. The census found such images in nine of
the 20 sources, but every source also holds a non-uniform image with the entry set true. Building
the case would move no source, so it is recorded here and not built. The loss stands.

## Consequences

No source moved. A source holding only uniform interpolated images would be the trigger to build
the uniform case.
